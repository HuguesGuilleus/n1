use std::fs;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use hurl::runner::{RunnerOptionsBuilder, VariableSet, run};
use hurl::util::logger::{LoggerOptionsBuilder, Verbosity};
use hurl::util::path::ContextDir;
use hurl_core::input::Input;
use n1_core::proto_http::{HTTPServer, HTTPServerArc};
use n1_core::{Common, init_dev};
use n1_tool::DBMemory;
use tokio::net::TcpListener;
use tokio::spawn;

#[tokio::test(flavor = "multi_thread")]
async fn hurl_tests() {
    // Server
    let mut token_key = [0u8; 64];
    for i in 0..token_key.len() {
        token_key[i] = i as u8;
    }
    let db = DBMemory::new();
    let common = Arc::new(Common::new(&db).await.unwrap());
    init_dev(&db, common.clone()).await.unwrap();
    let server = HTTPServerArc(Arc::new(HTTPServer {
        db,
        common,
        token_key,
    }));

    let addr: SocketAddr = ([127, 0, 0, 1], 8000).into();
    let listener = TcpListener::bind(addr).await.unwrap();
    spawn(n1_tool::proto_http::run(listener, server));

    // Index hurl files
    let mut paths: Vec<_> = std::fs::read_dir("tests")
        .unwrap()
        .map(|entry| format!("tests/{}", entry.unwrap().file_name().to_str().unwrap()))
        .filter(|path| path.ends_with(".hurl"))
        .collect();
    paths.sort();

    // Run HURL tests
    for path in paths {
        let content: String = fs::read_to_string(&path).unwrap();
        let result = run(
            &content,
            Some(&Input::new(&path)),
            &RunnerOptionsBuilder::new()
                .context_dir(&ContextDir::new(Path::new(""), Path::new("tests")))
                .build(),
            &VariableSet::new(),
            &LoggerOptionsBuilder::new()
                .verbosity(Some(Verbosity::VeryVerbose))
                .color(true)
                .build(),
        )
        .unwrap();
        if !result.errors().is_empty() {
            panic!()
        }
    }
}
