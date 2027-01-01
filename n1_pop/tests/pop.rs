use n1_pop::{ConstServer, run_authorization};
use tokio::io::BufReader;
use tokio_util::compat::TokioAsyncReadCompatExt;

#[tokio::test]
async fn with_const() {
    use std::str::from_utf8;
    let mut reader = BufReader::new(
        concat!(
            "APOP 1 2\r\n",
            "LIST\r\n",
            "LIST 2\r\n",
            "RETR 2\r\n",
            "DELE 2\r\n",
            "NOOP\r\n",
            "QUIT\r\n",
        )
        .as_bytes(),
    );
    let mut out = Vec::new();
    run_authorization(&mut reader, &mut out, ConstServer {}).await.unwrap();
    assert_eq!(
        concat![
            "+OK POP3 server ready <1896.697170952@dbc.mtview.ca.us>\r\n",
            // For APOP
            "+OK\r\n",
            // For LIST
            "+OK\r\n",
            "1 116\r\n",
            "2 88\r\n",
            ".\r\n",
            // LIST 2
            "+OK 2 88\r\n",
            // RETR 2
            "+OK\r\n",
            "From: sarah@foo.bar\r\n",
            "To: eve@bar.foo\r\n",
            "Date: 27 Aug 76 0932 PDT\r\n",
            "\r\n",
            "Bonjour tout le monde!\r\n",
            ".\r\n",
            // DELE 2
            "+OK\r\n",
            // NOOP
            "+OK\r\n",
            // QUIT
            "+OK\r\n",
        ],
        from_utf8(&out).unwrap(),
    );
}

#[tokio::test]
async fn with_client() {
    let (stream_server, stream_client) = tokio::io::duplex(8 * 1024);

    tokio::spawn(async {
        let (reader, mut writer) = tokio::io::split(stream_server);
        run_authorization(&mut BufReader::new(reader), &mut writer, ConstServer {}).await.unwrap();
    });

    let mut client = async_pop::new(stream_client.compat()).await.unwrap();
    client.apop("id", "hash").await.unwrap();

    client.quit().await.unwrap();

    println!("end");
}
