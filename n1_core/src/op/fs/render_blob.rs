use n1_html::{HTML, Q, js};
use n1_tool::{Chunk, chuncks_len};

use crate::op::compo::LOGIN_JS_CONNECTED;
use crate::op::fs::{FSState, get_full_path};
use crate::op::{EntityAndObjectDTO, EntityAndObjectNullDTO, compo};
use crate::{OpRequest, Result, front};

pub async fn fs_render_blob(
    r: OpRequest<EntityAndObjectNullDTO>,
    fs: &FSState,
    chunks: &[Chunk],
) -> Result<String> {
    let owner = r.common.get_entity(r.dto.owner).await?;
    let path = get_full_path(&fs, r.dto.owner, r.dto.object)?;
    let path_str = {
        let mut s = String::new();
        for (_, name) in &path {
            s.push_str(name);
            s.push('/');
        }
        s.pop();
        s
    };
    let name = path.last().map(|(_, name)| *name).unwrap_or_default();

    let lang = r.common.lang;
    let page = HTML
        << (
            ("html lang=", lang.code),
            ("head", front::HEAD, ("title", &path_str)),
            (
                "body",
                compo::goto_main(lang),
                (
                    "header.fh.gap",
                    ("h1.fh.gap", ("div.bl", "@", owner.name())),
                    || {
                        path.iter().map(|(id, name)| {
                            (
                                (
                                    "a.bl href=",
                                    EntityAndObjectNullDTO { owner: r.dto.owner, object: *id },
                                ),
                                *name,
                                (r.dto.object != *id).then(|| "/"),
                            )
                        })
                    },
                    compo::header_menu_logged(lang),
                ),
                (
                    "main id=main",
                    ("div id=out", ""),
                    (
                        "div.fh.gap.mv",
                        ("button.bl onclick=rm()", lang.common_remove),
                        ("label.act.bl for=filesInput", lang.fs_upload),
                        (
                            "input type=file id=filesInput hidden oninput=upload(filesInput.files[0])",
                            "",
                        ),
                        (
                            (
                                "a.bl href=/;fs.direct.get/",
                                EntityAndObjectDTO { owner: r.dto.owner, object: r.dto.object },
                                " download=",
                                Q(name),
                            ),
                            lang.common_download,
                        ),
                        compo::refresh(lang),
                    ),
                    ("div", lang.fs_size, chuncks_len(chunks), "B"),
                ),
            ),
            (
                "script",
                LOGIN_JS_CONNECTED,
                js! {
                    const
                    {html compo::fetcher_js(lang)},
                    {html compo::REFRESH_JS},
                    rm = _ => F(fetch("/:fs.direct.rm", {
                        method: "PUT",
                        body: JSON.stringify({
                            owner: {extern r.dto.owner},
                            object: {extern r.dto.object},
                        })
                    }), out),
                    upload = file => {
                        F(fetch("/;fs.direct.set/"+[{extern r.dto.owner},{extern r.dto.object}], {
                            method: "PUT",
                            body: file,
                        }), out, 1)
                    };
                },
            ),
        );

    Ok(page)
}
