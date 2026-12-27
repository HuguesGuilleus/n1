use n1_html::{HTML, Q, js};

use crate::op::fs::{FSState, get_full_path};
use crate::op::{EntityAndObjectDTO, EntityAndObjectNullDTO, compo};
use crate::{OpRequest, Result, front};

pub(super) async fn fs_render_text(
    r: OpRequest<EntityAndObjectNullDTO>,
    fs: &FSState,
    text: String,
) -> Result<String> {
    let owner = r.common.get_entity(r.dto.owner).await?;
    let path = get_full_path(&fs, r.dto.owner, r.dto.object)?;
    let name = path.last().map(|(_, name)| *name).unwrap_or_default();
    let path_str = {
        let mut s = String::new();
        for (_, name) in &path {
            s.push_str(name);
            s.push('/');
        }
        s.pop();
        s
    };
    let object = r.dto.object;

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
                    ("h1.fh.gap", ("div.bl", "@", owner.name()), || {
                        path.iter().map(|(id, name)| {
                            (
                                (
                                    "a.bl href=",
                                    EntityAndObjectNullDTO { owner: owner.id(), object: *id },
                                ),
                                *name,
                                (object != *id).then_some("/"),
                            )
                        })
                    }),
                    compo::header_menu_logged(lang),
                ),
                (
                    "div",
                    ("div.m id=out", ()),
                    (
                        "div.fh.gap.m",
                        ("button.bl onclick=rm()", lang.common_remove),
                        ("label.act.bl for=fileInput", lang.fs_upload),
                        (
                            "input type=file id=fileInput hidden oninput=upload(fileInput.files[0])",
                            (),
                        ),
                        (
                            (
                                "a.bl href=/;fs.direct.get/",
                                EntityAndObjectDTO { owner: owner.id(), object },
                                " download=",
                                Q(name),
                            ),
                            lang.common_download,
                        ),
                        ("button.bl onclick=save()", lang.common_save),
                    ),
                ),
                (
                    "main id=main",
                    (
                        "div.lines id=lines contenteditable",
                        || text.lines().map(|line| ("div", line)),
                        text.is_empty().then_some(("div", "")),
                    ),
                ),
            ),
            (
                "script",
                js! {
                    const
                    {html compo::fetcher_js(lang)},
                    rm = _ => F(fetch("/:fs.direct.rm", {
                        method: "PUT",
                        body: JSON.stringify({
                            owner: {extern owner.id()},
                            object: {extern object},
                        }),
                    }), out),
                    save = _ => F(fetch("/;fs.direct.set/"+{extern owner.id()}+","+{extern object}, {
                        method: "PUT",
                        body: lines.innerText
                    }), out, 1);
                },
            ),
        );

    Ok(page)
}
