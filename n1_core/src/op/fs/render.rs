use n1_tool::{DB, chuncks_len, read_all_chunks};

use crate::op::fs::{Entry, MAX_APP, fs_render_blob, fs_render_index, fs_render_text};
use crate::op::{AppID, EntityAndObjectNullDTO, Result};
use crate::{ErrorStep, OpRequest};

pub async fn fn_render(db: &impl DB, r: OpRequest<EntityAndObjectNullDTO>) -> Result<String> {
    r.token.check_access_read(r.dto.owner, AppID::FileSytem)?;

    let fs_guard = r.common.fs.get(r.dto.owner).await?;
    let fs = fs_guard.read().await;

    match fs
        .entries
        .get(&r.dto.object)
        .ok_or(ErrorStep::NotFoundObject {
            owner: r.dto.owner,
            object: r.dto.object,
            type_name: "fs-entry",
        })? {
        Entry::Directory { children, .. } => fs_render_index(r, &fs, children).await,
        Entry::File { parent, chunks } => {
            if MAX_APP <= chuncks_len(chunks) {
                return fs_render_blob(r, &fs, &chunks[..]).await;
            }

            let data = read_all_chunks(db, r.dto.owner, chunks).await?;
            if let Ok(text) = String::from_utf8(data) {
                fs_render_text(r, &fs, *parent, text).await
            } else {
                fs_render_blob(r, &fs, &chunks[..]).await
            }
        }
    }
}
