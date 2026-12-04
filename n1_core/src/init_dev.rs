use std::{collections::BTreeMap, str::FromStr, sync::Arc};

use n1_tool::DB;

use crate::{
    Common, OpRequest, Result,
    op::{
        AppID, Entity, EntityAndObjectDTO, Group, Name, Token, TokenItem, User, bio,
        fs::{MakeDTO, fs_direct_mkdir, fs_direct_mkfile, fs_direct_set},
        merge_rights, wiki,
    },
};

/// Add data for development purposes.
pub async fn init_dev(db: &impl DB, common: Arc<Common>) -> Result<()> {
    // Set entities
    {
        let mut entities_map = common.entities.write().await;
        entities_map.insert(
            1,
            Entity::Organization(crate::op::Organization {
                id: 1,
                name: Name::from_str("syndicate").unwrap(),
                entities: std::collections::BTreeSet::new(),
                default_access: 0,
                notice: "Contact local admin 00.00.00.00.00".to_string(),
            }),
        );

        entities_map.insert(
            101,
            Entity::User(User {
                itself: TokenItem { id: 101, access: 0 },
                name: Name::from_str("eve").unwrap(),
                password: "56".to_string(),
                is_admin: true,
                organization: TokenItem { id: 1, access: 0 },
                groups: [TokenItem::default(); Token::EXTERNAL_LEN],
            }),
        );

        entities_map.insert(
            201,
            Entity::Group(Group {
                gid: 201,
                name: Name::from_str("world").unwrap(),
                users: {
                    let mut users = BTreeMap::new();
                    users.insert(
                        102,
                        merge_rights([(AppID::FileSytem, false), (AppID::Wiki, true)]),
                    );
                    users
                },
                organization: 1,
            }),
        );
    }

    init_sarah_data(db, common.clone()).await;

    Ok(())
}

async fn init_sarah_data(db: &impl DB, common: Arc<Common>) {
    let uid = 103;
    let sarah_access = merge_rights([
        (AppID::FileSytem, true),
        (AppID::Bio, true),
        (AppID::Wiki, true),
    ]);
    let external = {
        let mut external = [TokenItem::default(); Token::EXTERNAL_LEN];
        external[0] = TokenItem {
            id: 201,
            access: merge_rights([(AppID::FileSytem, false)]),
        };
        external
    };
    common.entities.write().await.insert(
        uid,
        Entity::User(User {
            itself: TokenItem {
                id: uid,
                access: sarah_access,
            },
            name: Name::from_str("sarah").unwrap(),
            password: "21".to_string(),
            is_admin: false,
            organization: TokenItem { id: 1, access: 0 },
            groups: {
                let mut external = [TokenItem::default(); Token::EXTERNAL_LEN];
                external[0] = TokenItem {
                    id: 201,
                    access: merge_rights([(AppID::FileSytem, false)]),
                };
                external
            },
        }),
    );

    let token = Token {
        itself: TokenItem {
            id: uid,
            access: sarah_access,
        },
        is_admin: false,
        organization: TokenItem { id: 1, access: 0 },
        groups: external,
    };

    // Bio
    bio::set(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: bio::BioSetDTO {
                owner: uid,
                content: concat!(
                    "me+https://github.com/octocat Octocat\n",
                    "me+https://octocat.github.io Website\n",
                    "https://github.com/octocat/Hello-World My hello world example\n",
                    "https://github.blog\n",
                    "Hello World ...",
                )
                .to_string(),
            },
        },
    )
    .await
    .unwrap();

    // File system
    fs_direct_mkdir(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: MakeDTO {
                owner: uid,
                path: "dir/sub/".to_string(),
            },
        },
    )
    .await
    .unwrap();

    let hello_id = fs_direct_mkfile(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: MakeDTO {
                owner: uid,
                path: "dir/sub/hello.txt".to_string(),
            },
        },
    )
    .await
    .unwrap();

    fs_direct_set(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: EntityAndObjectDTO {
                owner: uid,
                object: hello_id,
            },
        },
        &b"Hello World\r\n"[..],
    )
    .await
    .unwrap();

    // Wiki
    wiki::article_new(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: wiki::NewArticleDTO {
                owner: uid,
                title: "Hello Wiki".to_string(),
                slug: Name::from_str("hello").unwrap(),
                content: "Hello Wiki\r\n".to_string(),
            },
        },
    )
    .await
    .unwrap();
}
