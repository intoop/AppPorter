use rquickjs::{Ctx, Function, Object};

use crate::{porter::helpers::define_helpers, prelude::*};

define_helpers! {
    getFileMetadata(path: String) {
        async,
        json: true,
        impl: {
            crate::transaction::helper::get_file_metadata(&path)
                .await
                .map(|metadata| serde_json::to_string(&metadata).unwrap_or_else(|_| "{}".to_string()))
                .map_err(anyhow::Error::msg)
        }
    },
    extractFile(archive_path: String, selected_path: String, password: Option<String>) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::extract_file(&archive_path, &selected_path, password.as_deref())
                .await
                .map(|path| path.to_string_lossy().to_string())
                .map_err(anyhow::Error::msg)
        }
    },
    getLibrary(library_id: Option<String>) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::get_library(library_id.as_deref())
                .await
                .map(|path| path.to_string_lossy().to_string())
                .map_err(anyhow::Error::msg)
        }
    },
    joinPaths(path1: String, path2: String) {
        sync,
        json: false,
        impl: {
            Ok(crate::transaction::helper::join_paths(&path1, &path2).to_string_lossy().to_string())
        }
    },
    generateAppId() {
        sync,
        json: false,
        impl: {
            crate::transaction::helper::generate_app_id().map_err(anyhow::Error::msg)
        }
    },
    selectPath(path: String) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::select_path(&path)
                .await
                .map_err(anyhow::Error::msg)
        }
    },
    archiveSelectPath(path: String) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::archive_select_path(&path)
                .await
                .map_err(anyhow::Error::msg)
        }
    }
}
