use crate::op::EntityAndObjectNullDTO;
use crate::op::fs::FSState;
use crate::{OpRequest, Result};

pub(super) async fn fs_render_text(
    _r: OpRequest<EntityAndObjectNullDTO>,
    _fs: &FSState,
    _parent: u32,
    _text: String,
) -> Result<String> {
    Ok("todo ...\r\n".to_string())
}
