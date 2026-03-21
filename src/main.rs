#![doc = include_str!("../README.md")]

use std::fs;

use anyhow::Context;
use clap::Parser;
use json::Map;
use log::{debug, error, info, trace};
use serde_json as json;
use vpn_link_serde::{Hysteria2, Protocol, Shadowsocks, Trojan, VLess, VMess};

/// check is `s` link or not
///
/// # Examples
/// ```
/// assert!(is_link("https://google.com"));
/// assert!(!is_link("not a link"));
/// ```
fn is_link(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

/// fetch file from net
fn fetch_file(url: &str) -> anyhow::Result<String> {
    trace!("fetching file from \"{url}\"");

    Ok(reqwest::blocking::get(url)?.text()?)
}

/// read file from filesystem
fn read_file(path: &str) -> anyhow::Result<String> {
    trace!("reading file from \"{path}\"");

    Ok(fs::read_to_string(path)?)
}

/// get file source from net (if `path` is link) or from filesystem
fn get_file(path: &str) -> anyhow::Result<String> {
    debug!("getting file from \"{path}\"");

    if is_link(path) {
        fetch_file(path).context(format!("can't fetch file from \"{path}\""))
    } else {
        read_file(path).context(format!("can't read file from \"{path}\""))
    }
}

/// get file source using `get_file` if `read_from_arg` true
/// or return `arg` if `read_from_arg` false
fn get_file_from_arg(arg: String, read_from_arg: bool) -> anyhow::Result<String> {
    if read_from_arg {
        Ok(arg)
    } else {
        get_file(&arg)
    }
}

/// create outbound with json format using `link`
fn create_outbound(link: &str) -> anyhow::Result<json::Value> {
    trace!("processing link {link}");

    Ok(
        // parse vpn link and match protocol
        match Protocol::parse(link).context(format!("can't parse vpn link \"{link}\""))? {
            Protocol::VLess(VLess { config }) => json::json!({
                "type": "vless",
                "tag": config.remark.unwrap_or(link.to_string()),

                "server": config.address,
                "server_port": config.port,
                "uuid": config.id,
                "flow": config.flow.unwrap_or_default(),
                "network": config.r#type,
                "packet_encoding": config.encryption.unwrap_or_default(),
            }),
            Protocol::VMess(VMess { config }) => json::json!({
                "type": "vmess",
                "tag": config.ps.unwrap_or(link.to_string()),

                "server": config.add,
                "server_port": config.port,
                "uuid": config.id,
                "security": config.scy.unwrap_or("none".to_string()),
                "alter_id": config.aid.unwrap_or_default(),
                "network": config.net.unwrap_or_default(),
            }),
            Protocol::Trojan(Trojan { config }) => json::json!({
                "type": "trojan",
                "tag": config.remark.unwrap_or(link.to_string()),

                "server": config.address,
                "server_port": config.port,
                "password": config.password,
                "network": config.r#type.unwrap_or_default(),
            }),
            Protocol::Shadowsocks(Shadowsocks { config }) => json::json!({
                "type": "shadowsocks",
                "tag": config.tag.unwrap_or(link.to_string()),

                "server": config.address,
                "server_port": config.port,
                "method": config.method,
                "password": config.password,
                "plugin": config.plugin.unwrap_or_default(),
            }),
            Protocol::Hysteria2(Hysteria2 { config }) => json::json!({
                "type": "shadowsocks",
                "tag": config.fragment.unwrap_or(link.to_string()),

                "server": config.host,
                "server_port": config.port,
            }),
        },
    )
}

/// create sing-box config using `sub` and `template`
/// with json format
fn create_config(sub: &str, template: &str) -> anyhow::Result<json::Value> {
    info!("creating config");

    // parse template to json
    let mut template =
        json::from_str::<Map<String, json::Value>>(template).context("can't parse template")?;

    debug!("processing subscription");

    // insert outbounds to template
    let _ = template.insert(
        "outbounds".to_string(),
        json::Value::Array(
            sub.lines()
                .map(create_outbound)
                .enumerate()
                .filter_map(|(i, x)| {
                    if let Err(ref e) = x {
                        error!("can't parse link at line {i}: {e}");
                    }

                    x.ok()
                })
                .collect::<Vec<_>>(),
        ),
    );

    // return template with outbounds
    Ok(json::Value::Object(template))
}

/// arguments structure for clap
#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[clap(help = "Path or url to subscriprion")]
    sub: String,

    #[clap(help = "Path or url to template")]
    template: String,

    #[arg(
        short,
        long,
        help = "Read subscription from argument",
        default_value_t = false
    )]
    sub_from_arg: bool,

    #[arg(
        short,
        long,
        help = "Read template from argument",
        default_value_t = false
    )]
    template_from_arg: bool,
}

fn main() -> anyhow::Result<()> {
    // initialize logger
    env_logger::init();

    // parse arguments
    let args = Args::parse();

    // read subscription and template
    let sub = get_file_from_arg(args.sub, args.sub_from_arg).context("can't get subscription")?;
    let template =
        get_file_from_arg(args.template, args.template_from_arg).context("can't get template")?;

    // generate config and print it to stdout
    println!(
        "{}",
        json::to_string(&create_config(&sub, &template).context("can't create config")?)
            .context("can't convert config to string")?
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// check `is_link` for any valid string, it souldn't crash
        #[test]
        fn test_is_link_doesnt_crash(s in "\\PC*") {
            let _ = is_link(&s);
        }

        /// check `is_link` for any http links
        #[test]
        fn test_is_link_detects_all_http_links(s in r"http://\\PC*") {
            assert!(is_link(&s))
        }

        /// check `is_link` for any https links
        #[test]
        fn test_is_link_detects_all_https_links(s in r"https://\\PC*") {
            assert!(is_link(&s))
        }

        /// check `create_outbound` for any valid string, it souldn't crash
        #[test]
        fn test_create_outbound_doesnt_crash(s in r"\\PC*") {
            let _ = create_outbound(&s);
        }
    }
}
