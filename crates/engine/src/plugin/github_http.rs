//! The offline edition has no HTTP client. Plugin installation by URL and the update check still
//! call here, and every call is refused before a name is looked up or a socket is opened.
//! See OFFLINE.md.

use super::github::FetchError;

/// Maximum size of a desktop update package (one GiB). Kept for the updater's own size checks.
pub const MAX_PACKAGE: u64 = 1 << 30;

fn refused() -> FetchError {
    FetchError::Failed(crate::offline::NO_NETWORK.into())
}

/// Refused: nothing is requested.
pub fn get(_url: &str) -> Result<Vec<u8>, FetchError> {
    Err(refused())
}

/// Refused: nothing is requested and `to` is not created.
pub fn download(_url: &str, _to: &std::path::Path, _progress: &dyn Fn(u64, Option<u64>) -> bool) -> Result<(), FetchError> {
    Err(refused())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_request_is_refused_and_writes_nothing() {
        assert!(matches!(get("https://api.github.com/"), Err(FetchError::Failed(why)) if why == crate::offline::NO_NETWORK));
        let folder = tempfile::tempdir().unwrap();
        let to = folder.path().join("package.zip");
        assert!(download("https://github.com/a/b/releases/download/v1/a.zip", &to, &|_, _| true).is_err());
        assert!(!to.exists());
    }
}
