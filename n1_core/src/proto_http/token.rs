use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use crypto::hmac::Hmac;
use crypto::mac::{Mac, MacResult};
use crypto::sha2::Sha256;

use crate::op::{Token, TokenItem};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum TokenError {
    WrongPrefix,
    Base64Decode,
    TooShort,
    WrongSignature,
    Expired,
}

/// Maximal age of a token: 7 day.
/// The value can change.
const MAX_AGE: u64 = 7 * 24 * 3600;

pub fn token_encode(output: &mut String, token: &Token, key: &[u8], now: u64) {
    let mut buffer = [0u8; 9 + 10 + Token::EXTERNAL_LEN * 10 + 32];

    let mut buff = &mut buffer[..];
    buff = vli_encode_u64(buff, now << 1 | token.is_admin.then_some(1).unwrap_or(0));
    buff = vli_encode_u32(buff, token.itself.id);
    buff = vli_encode_u32(buff, token.itself.access);
    buff = vli_encode_u32(buff, token.organization.id);
    buff = vli_encode_u32(buff, token.organization.access);
    for item in token.groups {
        if item.id == 0 {
            continue;
        }
        buff = vli_encode_u32(buff, item.id);
        buff = vli_encode_u32(buff, item.access);
    }
    let rest_len = buff.len();
    let data_len = buffer.len() - rest_len;

    let mut h = Hmac::new(Sha256::new(), key);
    h.input(&buffer[..data_len]);
    h.raw_result(&mut buffer[data_len..][..32]);

    let result = &buffer[..data_len + 32];
    output.push_str("T2.");
    URL_SAFE_NO_PAD.encode_string(result, output);
}

pub fn token_decode(key: &[u8], now: u64, token: &str) -> Result<Token, TokenError> {
    if !token.starts_with("T2.") {
        return Err(TokenError::WrongPrefix);
    }
    let token = &token[3..];

    // base64 decode
    let mut buffer = [0u8; 9 + 10 + Token::EXTERNAL_LEN * 9 + 32];
    let end = URL_SAFE_NO_PAD
        .decode_slice(token, &mut buffer[..])
        .map_err(|_| TokenError::Base64Decode)?;
    let raw_data = &mut &buffer[..end];

    // Check signature
    if raw_data.len() <= 32 {
        return Err(TokenError::TooShort);
    }
    let signature = &raw_data[raw_data.len() - 32..];
    let raw_data = &mut &raw_data[..raw_data.len() - 32];
    let mut h = Hmac::new(Sha256::new(), key);
    h.input(raw_data);
    if h.result() != MacResult::new(signature) {
        return Err(TokenError::WrongSignature);
    }

    // Check time + is admin flag
    let time = vli_decode_u64(raw_data);
    let is_admin = time & 1 == 1;
    let time = time >> 1;
    if time < now - MAX_AGE || now < time {
        return Err(TokenError::Expired);
    }

    // Decode entity and access rights next
    let entity_id = vli_decode_u32(raw_data);
    let entity_access = vli_decode_u32(raw_data);
    let organization = TokenItem {
        id: vli_decode_u32(raw_data),
        access: vli_decode_u32(raw_data),
    };
    let mut access = [TokenItem { id: 0, access: 0 }; Token::EXTERNAL_LEN];
    for i in 0..Token::EXTERNAL_LEN {
        access[i].id = vli_decode_u32(raw_data);
        access[i].access = vli_decode_u32(raw_data);
    }

    Ok(Token {
        is_admin,
        itself: TokenItem {
            id: entity_id,
            access: entity_access,
        },
        organization,
        groups: access,
    })
}

#[test]
fn test_token() {
    let encoded = "T2.jaK_gE8FCQwIjBAFyHSp9rAzTnOvns13r7LoV-tYvD0DQK8iZPoVvLI";
    let token = Token {
        itself: TokenItem { id: 5, access: 9 },
        is_admin: true,
        organization: TokenItem { id: 12, access: 8 },
        groups: [TokenItem { id: 0, access: 0 }; Token::EXTERNAL_LEN],
    };

    assert_eq!(token, token_decode(b"key", 1780998183, encoded).unwrap());
    let mut s = String::new();
    token_encode(&mut s, &token, b"key", 1780998183);
    assert_eq!(encoded, s.as_str());
}

macro_rules! vli_decode {
    ($f:ident, $n:ty) => {
        fn $f(bytes: &mut &[u8]) -> $n {
            let mut n: $n = 0;
            let mut last;
            while 0 < bytes.len() {
                last = bytes[0];
                n = (n << 7) | (last & 0b0111_1111) as $n;
                *bytes = &bytes[1..];
                if last & 0b1000_0000 == 0 {
                    break;
                }
            }
            n
        }
    };
}
vli_decode!(vli_decode_u32, u32);
vli_decode!(vli_decode_u64, u64);

macro_rules! vli_encode {
    ($f:ident, $n:ty) => {
        fn $f(buff: &mut [u8], mut n: $n) -> &mut [u8] {
            if n == 0 {
                buff[0] = 0;
                return &mut buff[1..];
            }
            let mut len: usize = 0;
            while n != 0 {
                buff[len] = n as u8 | 0b1000_0000;
                n >>= 7;
                len += 1;
            }
            // buff[len - 1] &= 0b0111_1111;
            buff[0] &= 0b0111_1111;
            buff[..len].reverse();
            &mut buff[len..]
        }
    };
}
vli_encode!(vli_encode_u32, u32);
vli_encode!(vli_encode_u64, u64);

#[test]
fn test_vli_single() {
    let data: [(&'static [u8], u32); _] = [
        (&[0], 0),
        (&[0x81, 0x01], 129),
        (&[0x81, 0x00], 128),
        (&[0xC0, 0x00], 8192),
        (&[0xFF, 0x7F], 16383),
        (&[0xFF, 0xFF, 0xFF, 0x7F], 268435455),
    ];
    for (encoded, n) in data {
        let mut buff = [0u8; 5];
        let rest = vli_encode_u32(&mut buff[..], n);
        assert_eq!(rest.len(), 5 - encoded.len());
        assert_eq!(&buff[..encoded.len()], encoded);

        let encoded_buff = encoded;
        assert_eq!(vli_decode_u32(&mut &encoded_buff[..]), n);
    }
}
#[test]
fn test_vli_multiple() {
    let data = &mut &[0x81u8, 0x01, 0xC0, 0x00][..];
    assert_eq!([vli_decode_u32(data), vli_decode_u32(data)], [129, 8192]);
}
