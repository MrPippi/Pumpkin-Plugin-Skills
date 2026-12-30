//! What other plugins can ask. This file is the contract: whoever writes the other plugin needs
//! nothing else.
//!
//! A request is UTF-8 text, `1 <word> [amount] <player>`. The 1 is the version. The name comes last
//! because names of Bedrock players can have spaces.
//!
//!   1 balance Pippin       ->  ok 90
//!   1 take 10 Pippin       ->  ok 80, or: no not enough coins
//!   1 give 10 Pippin       ->  ok 90
//!
//! `no <reason>` is an answer the asking plugin has to expect. An error means that the request
//! itself is wrong.

use pumpkin_plugin_api::Server;

use crate::accounts;

const VERSION: &str = "1";
/// Plugins that may change balances. The server says who is asking, the asking plugin cannot.
const TRUSTED: &[&str] = &["my-shop"];

enum Request<'a> {
    Balance(&'a str),
    Change(i64, &'a str),
}

fn parse(text: &str) -> Option<Request<'_>> {
    let (version, rest) = text.split_once(' ')?;
    let (word, rest) = rest.split_once(' ')?;
    if version != VERSION {
        return None;
    }
    if word == "balance" {
        return Some(Request::Balance(rest));
    }
    let (amount, name) = rest.split_once(' ')?;
    // `u32` leaves out negative amounts: taking -10 would give 10
    let amount = i64::from(amount.parse::<u32>().ok()?);
    match word {
        "take" => Some(Request::Change(-amount, name)),
        "give" => Some(Request::Change(amount, name)),
        _ => None,
    }
}

pub async fn answer(server: &Server, sender: &str, message: &[u8]) -> Result<String, String> {
    let request = std::str::from_utf8(message).ok().and_then(parse).ok_or("expected: 1 <balance|take|give> [amount] <player>")?;
    let (by, name) = match request {
        Request::Balance(name) => (0, name),
        Request::Change(..) if !TRUSTED.contains(&sender) => return Ok("no this plugin may not change balances".to_string()),
        Request::Change(by, name) => (by, name),
    };
    let Some(player) = server.get_player_by_name(name) else { return Ok("no player is not online".to_string()) };
    Ok(match accounts::change(&player, by).await {
        Some(coins) => format!("ok {coins}"),
        None if by < 0 => "no not enough coins".to_string(),
        None => "no too many coins".to_string(),
    })
}
