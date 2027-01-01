use std::fmt::Display;
use std::io::Write;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};

#[allow(dead_code)]
pub struct ConstServer {}

impl ConstServer {
    // Copy some part from https://datatracker.ietf.org/doc/html/rfc822#appendix-A
    const MESSAGE_1: &'static str = concat!(
        "From: Jones@Group.Org\r\n",
        "Sender: Secy@Other-Group\r\n",
        "Date: 26 Aug 76 1430 EDT\r\n",
        "To: Sam.Irving@Other-Host\r\n",
        "\r\n",
        "Hello World!",
    );
    const MESSAGE_2: &'static str = concat!(
        "From: sarah@foo.bar\r\n",
        "To: eve@bar.foo\r\n",
        "Date: 27 Aug 76 0932 PDT\r\n",
        "\r\n",
        "Bonjour tout le monde!",
    );

    /// List all message information (id, size).
    pub fn list(&self) -> &[(u32, u32)] {
        const LIST: &[(u32, u32)] =
            &[(1, ConstServer::MESSAGE_1.len() as u32), (2, ConstServer::MESSAGE_2.len() as u32)];
        LIST
    }

    pub fn get(&self, id: u32) -> std::io::Result<&[u8]> {
        match id {
            1 => Ok(ConstServer::MESSAGE_1.as_bytes()),
            2 => Ok(ConstServer::MESSAGE_2.as_bytes()),
            _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        }
    }
}

pub async fn run_authorization<R, W>(
    reader: &mut BufReader<R>,
    writer: &mut W,
    server: ConstServer,
) -> std::io::Result<()>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    writer.write_all(b"+OK POP3 server ready <1896.697170952@dbc.mtview.ca.us>\r\n").await?;

    let mut line = String::new();
    loop {
        line.clear();
        reader.read_line(&mut line).await?;
        line.make_ascii_uppercase();
        match line.trim() {
            _ if let Some(_) = line.strip_prefix("APOP") => {
                writer.write_all(b"+OK\r\n").await?;
                // maildrop locked and ready
                run_transactionnal(reader, writer, server).await?;
                return Ok(());
            }
            "QUIT" => {
                writer.write_all(b"+OK\r\n").await?;
                return Ok(());
            }
            _ => {
                writer.write(b"-ERR unknown command\r\n").await?;
            }
        };
    }
}

/// Run in trasactional mode.
async fn run_transactionnal<R, W>(
    reader: &mut BufReader<R>,
    writer: &mut W,
    server: ConstServer,
) -> std::io::Result<()>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut line = String::new();
    let mut buff = Vec::new();
    loop {
        line.clear();
        buff.clear();
        reader.read_line(&mut line).await?;
        line.make_ascii_uppercase();
        match line.trim() {
            "LIST" => {
                buff.extend_from_slice(b"+OK\r\n");
                for (id, size) in server.list() {
                    let _ = buff.write_fmt(format_args!("{} {}\r\n", id, size));
                }
                buff.extend_from_slice(b".\r\n");
                writer.write_all(buff.as_slice()).await?;
            }
            line @ _ if let Some(l) = line.strip_prefix("LIST ") => {
                let id = match l.parse::<u32>() {
                    Ok(id) => id,
                    Err(err) => {
                        writer.write_all(print_error(&mut buff, err)).await?;
                        continue;
                    }
                };
                match server.list().iter().filter(|(mail_id, _)| *mail_id == id).next() {
                    Some((id, size)) => {
                        let _ = buff.write_fmt(format_args!("+OK {id} {size}\r\n"));
                        writer.write_all(&buff).await?;
                    }
                    None => writer.write_all(print_error(&mut buff, "not found")).await?,
                };
            }
            line @ _ if let Some(l) = line.strip_prefix("RETR ") => {
                let id = match l.parse::<u32>() {
                    Ok(id) => id,
                    Err(err) => {
                        writer.write_all(print_error(&mut buff, err)).await?;
                        continue;
                    }
                };
                match server.get(id) {
                    Ok(msg) => {
                        buff.extend_from_slice(b"+OK\r\n");
                        buff.extend_from_slice(msg);
                        buff.extend_from_slice(b"\r\n.\r\n");
                        writer.write_all(&buff[..]).await?;
                    }
                    Err(_) => writer.write_all(print_error(&mut buff, "not found")).await?,
                };
            }
            line @ _ if let Some(l) = line.strip_prefix("DELE ") => {
                let _ = match l.parse::<u32>() {
                    Ok(id) => id,
                    Err(err) => {
                        writer.write_all(print_error(&mut buff, err)).await?;
                        continue;
                    }
                };
                buff.extend_from_slice(b"+OK\r\n");
                writer.write_all(&buff).await?;
            }
            "NOOP" => {
                buff.extend_from_slice(b"+OK\r\n");
                writer.write_all(&buff).await?;
            }
            "QUIT" => {
                buff.extend_from_slice(b"+OK\r\n");
                writer.write_all(&buff).await?;
                return Ok(());
            }
            _ => {
                writer.write(b"-ERR unknown command\r\n").await?;
            }
        };
    }
}

fn print_error(buff: &mut Vec<u8>, err: impl Display) -> &[u8] {
    buff.extend_from_slice(b"-ERR ");
    let _ = buff.write_fmt(format_args!("{}", err));
    buff.extend_from_slice(b"\r\n");
    &buff[..]
}
