//! Downloads go to the Downloads folder. Edit PDF downloads go to Brisk's `tmp/` without a
//! dialog and open in a new PDF tab when complete (see `pdf_bridge`).

use cef::*;

wrap_download_handler! {
    pub struct BriskDownload {}
    impl DownloadHandler {
        // The binding's default returns 0, which cancels every download.
        fn can_download(
            &self,
            _browser: Option<&mut Browser>,
            _url: Option<&CefString>,
            _request_method: Option<&CefString>,
        ) -> ::std::os::raw::c_int {
            1
        }

        fn on_before_download(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            suggested_name: Option<&CefString>,
            callback: Option<&mut BeforeDownloadCallback>,
        ) -> i32 {
            let Some(callback) = callback else { return 0 };
            let name = suggested_name.map(|n| n.to_string()).unwrap_or_default();
            if let Some(item) = download_item {
                let urls = [CefString::from(&item.original_url()).to_string(), CefString::from(&item.url()).to_string()];
                if let Some(path) = crate::pdf_bridge::claim_download(item.id(), &urls, &name) {
                    callback.cont(Some(&CefString::from(path.to_string_lossy().as_ref())), 0);
                    return 1;
                }
            }
            // Keep only the file name: a server-suggested name must not pick the folder.
            let name = std::path::Path::new(&name).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "download".into());
            let folder = dirs::download_dir().unwrap_or_else(std::env::temp_dir);
            let path = folder.join(name).to_string_lossy().to_string();
            crate::log(&format!("download: {path}"));
            callback.cont(Some(&CefString::from(path.as_str())), 1);
            1
        }

        fn on_download_updated(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            _callback: Option<&mut DownloadItemCallback>,
        ) {
            if let Some(item) = download_item {
                crate::pdf_bridge::download_updated(item.id(), item.is_complete() == 1, item.is_canceled() == 1);
            }
        }
    }
}
