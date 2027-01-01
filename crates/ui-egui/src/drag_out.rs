//! Dragging a page out of the window: the drop hands the other application a one-page PDF.
//!
//! Inside the window a thumbnail drag reorders the document. Once the pointer leaves the window, the same drag becomes
//! an OLE drag source carrying `CF_HDROP` for a one-page PDF written under the temporary folder. Windows sets mouse
//! capture while the button is down, so the window keeps receiving the pointer positions it needs to notice the exit.

use std::path::{Path, PathBuf};

/// What the application the page was dropped on asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropEffect {
    /// Nobody took the drop, or the drop was refused: no file was handed over.
    None,
    /// The other application took a copy; our temporary file stays where it is.
    Copy,
    /// The other application asked to move the file; the page in the document is untouched either way.
    Move,
}

/// The file name a dragged page is handed over as: `<document> - page <n>.pdf`, numbered from one.
pub fn file_name(stem: &str, page: usize) -> String {
    let mut clean = String::with_capacity(stem.len());
    for c in stem.chars() {
        clean.push(if c.is_control() || "\\/:*?\"<>|".contains(c) { '-' } else { c });
    }
    let clean = clean.trim().trim_matches('.');
    let stem = if clean.is_empty() { "Document" } else { clean };
    format!("{stem} - page {}.pdf", page + 1)
}

/// The stem a dragged page is named after: the document's own name without its `.pdf` extension.
pub fn document_stem(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| name.to_string())
}

/// Where a dragged page is written before the drop: `<temp>/MeroPDF Editor/<document> - page <n>.pdf`.
///
/// One file per page, overwritten on every drag, so a repeat drag never leaves a second copy behind.
pub fn page_file(stem: &str, page: usize) -> PathBuf {
    std::env::temp_dir().join("MeroPDF Editor").join(file_name(stem, page))
}

/// Hand `path` to another application as a file drop, blocking until the drop finishes.
#[cfg(target_os = "windows")]
pub fn drag_file(path: &Path) -> Result<DropEffect, String> {
    windows_impl::drag_file(path)
}

/// Dragging a page out of the window is a Windows drop source.
#[cfg(not(target_os = "windows"))]
pub fn drag_file(_path: &Path) -> Result<DropEffect, String> {
    Err("dragging a page out of the window is Windows only".to_string())
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::DropEffect;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use windows::core::{implement, Error, Ref, Result as WinResult, BOOL, HRESULT};
    use windows::Win32::Foundation::{DV_E_FORMATETC, E_NOTIMPL, E_POINTER, HGLOBAL, POINT, S_FALSE, S_OK};
    use windows::Win32::System::Com::{
        IAdviseSink, IDataObject, IDataObject_Impl, IEnumFORMATETC, IEnumFORMATETC_Impl, IEnumSTATDATA, DATADIR_GET,
        DVASPECT_CONTENT, FORMATETC, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::{
        DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_MOVE,
        DROPEFFECT_NONE,
    };
    use windows::Win32::System::SystemServices::{MODIFIERKEYS_FLAGS, MK_LBUTTON};
    use windows::Win32::UI::Shell::DROPFILES;

    /// `CF_HDROP`: a list of file names, the format Explorer, the desktop and every mail client take a file as.
    const CF_HDROP: u16 = 15;

    /// The format the drag offers: one file name, in global memory.
    fn file_format() -> FORMATETC {
        FORMATETC {
            cfFormat: CF_HDROP,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        }
    }

    fn matches(format: &FORMATETC) -> bool {
        format.cfFormat == CF_HDROP && format.tymed & TYMED_HGLOBAL.0 as u32 != 0
    }

    /// A `DROPFILES` block in global memory holding `path`, the layout `CF_HDROP` hands a drop target.
    fn hdrop(path: &Path) -> WinResult<HGLOBAL> {
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .chain(std::iter::once(0))
            .collect();
        let header = std::mem::size_of::<DROPFILES>();
        let bytes = header + wide.len() * std::mem::size_of::<u16>();
        unsafe {
            let handle = GlobalAlloc(GMEM_MOVEABLE, bytes)?;
            let block = GlobalLock(handle);
            if block.is_null() {
                return Err(Error::from_hresult(E_POINTER));
            }
            let files = DROPFILES {
                pFiles: header as u32,
                pt: POINT { x: 0, y: 0 },
                fNC: BOOL(0),
                fWide: BOOL(1),
            };
            std::ptr::copy_nonoverlapping(&files as *const DROPFILES as *const u8, block as *mut u8, header);
            std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, (block as *mut u8).add(header), wide.len() * 2);
            let _ = GlobalUnlock(handle);
            Ok(handle)
        }
    }

    /// The formats a drag offers, as the shell's own enumerator would: one entry, `CF_HDROP`.
    #[implement(IEnumFORMATETC)]
    struct Formats {
        formats: Vec<FORMATETC>,
        next: AtomicUsize,
    }

    impl Formats {
        fn new(formats: Vec<FORMATETC>) -> Self {
            Formats { formats, next: AtomicUsize::new(0) }
        }
    }

    impl IEnumFORMATETC_Impl for Formats_Impl {
        fn Next(&self, celt: u32, rgelt: *mut FORMATETC, pceltfetched: *mut u32) -> HRESULT {
            if rgelt.is_null() {
                return E_POINTER;
            }
            let start = self.next.load(Ordering::SeqCst);
            let left = self.formats.len().saturating_sub(start);
            let taken = left.min(celt as usize);
            for (offset, format) in self.formats[start..start + taken].iter().enumerate() {
                unsafe { rgelt.add(offset).write(*format) };
            }
            self.next.store(start + taken, Ordering::SeqCst);
            if !pceltfetched.is_null() {
                unsafe { pceltfetched.write(taken as u32) };
            }
            if taken == celt as usize { S_OK } else { S_FALSE }
        }

        fn Skip(&self, celt: u32) -> WinResult<()> {
            let start = self.next.load(Ordering::SeqCst);
            let next = (start + celt as usize).min(self.formats.len());
            self.next.store(next, Ordering::SeqCst);
            if next == self.formats.len() { Ok(()) } else { Err(Error::from_hresult(S_FALSE)) }
        }

        fn Reset(&self) -> WinResult<()> {
            self.next.store(0, Ordering::SeqCst);
            Ok(())
        }

        fn Clone(&self) -> WinResult<IEnumFORMATETC> {
            let start = self.next.load(Ordering::SeqCst);
            let copy: IEnumFORMATETC = Formats::new(self.formats.clone()).into();
            let _ = start;
            Ok(copy)
        }
    }

    /// The dragged file, offered as `CF_HDROP`.
    #[implement(IDataObject)]
    struct PdfFile {
        path: std::path::PathBuf,
    }

    impl IDataObject_Impl for PdfFile_Impl {
        fn GetData(&self, pformatetcin: *const FORMATETC) -> WinResult<STGMEDIUM> {
            let format = unsafe { pformatetcin.as_ref() }.ok_or_else(|| Error::from_hresult(E_POINTER))?;
            if !matches(format) {
                return Err(Error::from_hresult(DV_E_FORMATETC));
            }
            let handle = hdrop(&self.path)?;
            Ok(STGMEDIUM {
                tymed: TYMED_HGLOBAL.0 as u32,
                u: STGMEDIUM_0 { hGlobal: handle },
                pUnkForRelease: std::mem::ManuallyDrop::new(None),
            })
        }

        fn GetDataHere(&self, _pformatetc: *const FORMATETC, _pmedium: *mut STGMEDIUM) -> WinResult<()> {
            Err(Error::from_hresult(E_NOTIMPL))
        }

        fn QueryGetData(&self, pformatetc: *const FORMATETC) -> HRESULT {
            match unsafe { pformatetc.as_ref() } {
                Some(format) if matches(format) => S_OK,
                _ => DV_E_FORMATETC,
            }
        }

        fn GetCanonicalFormatEtc(&self, _pformatectin: *const FORMATETC, _pformatectout: *mut FORMATETC) -> HRESULT {
            E_NOTIMPL
        }

        fn SetData(
            &self,
            _pformatetc: *const FORMATETC,
            _pmedium: *const STGMEDIUM,
            _frelease: BOOL,
        ) -> WinResult<()> {
            Err(Error::from_hresult(E_NOTIMPL))
        }

        fn EnumFormatEtc(&self, dwdirection: u32) -> WinResult<IEnumFORMATETC> {
            if dwdirection != DATADIR_GET.0 as u32 {
                return Err(Error::from_hresult(E_NOTIMPL));
            }
            Ok(Formats::new(vec![file_format()]).into())
        }

        fn DAdvise(
            &self,
            _pformatetc: *const FORMATETC,
            _advf: u32,
            _padvsink: Ref<IAdviseSink>,
        ) -> WinResult<u32> {
            Err(Error::from_hresult(E_NOTIMPL))
        }

        fn DUnadvise(&self, _dwconnection: u32) -> WinResult<()> {
            Err(Error::from_hresult(E_NOTIMPL))
        }

        fn EnumDAdvise(&self) -> WinResult<IEnumSTATDATA> {
            Err(Error::from_hresult(E_NOTIMPL))
        }
    }

    /// The drag loop's questions: carry on, drop, or cancel on Escape or when the button comes up.
    #[implement(IDropSource)]
    struct Source;

    impl IDropSource_Impl for Source_Impl {
        fn QueryContinueDrag(&self, fescapepressed: BOOL, grfkeystate: MODIFIERKEYS_FLAGS) -> HRESULT {
            if fescapepressed.as_bool() {
                return windows::Win32::Foundation::DRAGDROP_S_CANCEL;
            }
            if grfkeystate.0 & MK_LBUTTON.0 == 0 {
                return windows::Win32::Foundation::DRAGDROP_S_DROP;
            }
            S_OK
        }

        fn GiveFeedback(&self, _dweffect: DROPEFFECT) -> HRESULT {
            windows::Win32::Foundation::DRAGDROP_S_USEDEFAULTCURSORS
        }
    }

    pub(super) fn drag_file(path: &Path) -> Result<DropEffect, String> {
        // The window's own thread runs the drag loop, so it has to be OLE-initialised; a second initialisation on the
        // same thread is harmless (S_FALSE), and a thread that is already in another apartment still gets the drag.
        unsafe {
            let _ = OleInitialize(None);
            let data: IDataObject = PdfFile { path: path.to_path_buf() }.into();
            let source: IDropSource = Source.into();
            let mut effect = DROPEFFECT_NONE;
            let result = DoDragDrop(&data, &source, DROPEFFECT_COPY | DROPEFFECT_MOVE, &mut effect);
            if result.is_err() {
                return Err(format!("the drop could not start: {result:?}"));
            }
            Ok(if effect == DROPEFFECT_COPY {
                DropEffect::Copy
            } else if effect == DROPEFFECT_MOVE {
                DropEffect::Move
            } else {
                DropEffect::None
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{document_stem, file_name, page_file};

    #[test]
    fn a_dragged_page_is_named_after_its_document_and_numbered_from_one() {
        assert_eq!(file_name("form", 0), "form - page 1.pdf");
        assert_eq!(file_name("form", 11), "form - page 12.pdf");
    }

    #[test]
    fn a_document_name_a_path_cannot_hold_is_cleaned_up() {
        assert_eq!(file_name("Q3: draft/final?", 2), "Q3- draft-final- - page 3.pdf");
        assert_eq!(file_name("   ", 0), "Document - page 1.pdf");
        assert_eq!(file_name("...", 0), "Document - page 1.pdf");
    }

    #[test]
    fn a_documents_own_name_loses_its_extension() {
        assert_eq!(document_stem("form.pdf"), "form");
        assert_eq!(document_stem("Q3 draft.PDF"), "Q3 draft");
        assert_eq!(document_stem("no-extension"), "no-extension");
    }

    #[test]
    fn the_file_lands_in_its_own_folder_under_the_temporary_one() {
        let file = page_file("form", 4);
        assert_eq!(file.file_name().unwrap().to_string_lossy(), "form - page 5.pdf");
        assert_eq!(file.parent().unwrap().file_name().unwrap().to_string_lossy(), "MeroPDF Editor");
        assert_eq!(file.parent().unwrap().parent().unwrap(), std::env::temp_dir());
    }
}
