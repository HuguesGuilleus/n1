use std::collections::BTreeSet;
use std::str::FromStr;
use std::sync::Arc;

use n1_tool::DB;

use crate::op::fs::{MakeDTO, fs_direct_mkdir, fs_direct_mkfile, fs_direct_set};
use crate::op::{
    AppID, Entity, EntityAndObjectDTO, Group, Name, Token, TokenItem, User, bio, merge_rights,
    save_entities, wiki,
};
use crate::{Common, OpRequest, Result};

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
            2,
            Entity::Organization(crate::op::Organization {
                id: 2,
                name: Name::from_str("federation").unwrap(),
                entities: std::collections::BTreeSet::new(),
                default_access: 0,
                notice: "The federation!!!".to_string(),
            }),
        );

        let mut eve = User {
            itself: TokenItem { id: 101, access: 0 },
            name: Name::from_str("eve").unwrap(),
            password_key: [0u8; 64],
            password_hash: [0u8; 32],
            is_admin: true,
            organization: TokenItem { id: 1, access: 0 },
            groups: [TokenItem::default(); Token::EXTERNAL_LEN],
        };
        eve.set_password(db, "56").await.unwrap();
        entities_map.insert(101, Entity::User(eve));

        let mut eva = User {
            itself: TokenItem { id: 102, access: 0 },
            name: Name::from_str("eva").unwrap(),
            password_key: [0u8; 64],
            password_hash: [0u8; 32],
            is_admin: false,
            organization: TokenItem { id: 1, access: 0 },
            groups: [TokenItem::default(); Token::EXTERNAL_LEN],
        };
        eva.set_password(db, "89").await.unwrap();
        entities_map.insert(102, Entity::User(eva));

        entities_map.insert(
            201,
            Entity::Group(Group {
                id: 201,
                name: Name::from_str("world").unwrap(),
                users: {
                    let mut users = BTreeSet::new();
                    users.insert(102);
                    users
                },
                organization: 1,
            }),
        );
    }

    init_sarah_data(db, common.clone()).await;

    let entities = &common.entities.read().await;
    save_entities(db, entities).await.unwrap();

    Ok(())
}

async fn init_sarah_data(db: &impl DB, common: Arc<Common>) {
    let uid = 103;
    let sarah_access =
        merge_rights([(AppID::FileSytem, true), (AppID::Bio, true), (AppID::Wiki, true)]);
    let groups = {
        let mut external = [TokenItem::default(); Token::EXTERNAL_LEN];
        external[0] = TokenItem { id: 201, access: merge_rights([(AppID::FileSytem, false)]) };
        external
    };
    let mut sarah = User {
        itself: TokenItem { id: uid, access: sarah_access },
        name: Name::from_str("sarah").unwrap(),
        password_key: [0u8; 64],
        password_hash: [0u8; 32],
        is_admin: false,
        organization: TokenItem { id: 1, access: merge_rights([(AppID::Officer, true)]) },
        groups,
    };
    sarah.set_password(db, "21").await.unwrap();
    common.entities.write().await.insert(uid, Entity::User(sarah));

    let token = Token {
        itself: TokenItem { id: uid, access: sarah_access },
        is_admin: false,
        organization: TokenItem { id: 1, access: 0 },
        groups,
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
            dto: MakeDTO { owner: uid, path: "dir/sub/".to_string() },
        },
    )
    .await
    .unwrap();

    let hello_id = fs_direct_mkfile(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: MakeDTO { owner: uid, path: "dir/sub/hello.txt".to_string() },
        },
    )
    .await
    .unwrap();
    fs_direct_set(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: EntityAndObjectDTO { owner: uid, object: hello_id },
        },
        &b"Hello\nWorld\n!\n"[..],
    )
    .await
    .unwrap();

    let blob_id = fs_direct_mkfile(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: MakeDTO { owner: uid, path: "dir/sub/blob.bin".to_string() },
        },
    )
    .await
    .unwrap();
    fs_direct_set(
        db,
        OpRequest {
            common: common.clone(),
            token: token.clone(),
            dto: EntityAndObjectDTO { owner: uid, object: blob_id },
        },
        &[0xFF, 0xA0][..],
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
