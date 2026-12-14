use std::collections::HashMap;

pub const HOST: &str = "portable.liangdengyu.com";
const API: &str = "https://portable.liangdengyu.com";
const LEGACY: &str = "http://portable.liangdengyu.com:12345";

pub fn api_default(server: &str, api: &str) -> Option<&'static str> {
    let host = server.strip_suffix(":21116").unwrap_or(server);
    let production = server.is_empty() || host.eq_ignore_ascii_case(HOST);
    (production && (api.is_empty() || api.trim_end_matches('/').eq_ignore_ascii_case(LEGACY)))
        .then_some(API)
}

pub(super) fn migrate(options: &mut HashMap<String, String>) -> bool {
    let Some(old) = options.get("api-server").filter(|s| !s.is_empty()) else {
        return false;
    };
    let server = options
        .get("custom-rendezvous-server")
        .map_or("", String::as_str);
    let Some(new) = api_default(server, old) else {
        return false;
    };
    options.insert("api-server".into(), new.into());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_legacy_use_https_only_on_production() {
        for server in ["", HOST, "PORTABLE.liangdengyu.com:21116"] {
            assert_eq!(api_default(server, ""), Some(API));
            let mut opts = HashMap::from([
                ("custom-rendezvous-server".into(), server.into()),
                ("api-server".into(), format!("{LEGACY}/")),
            ]);
            assert!(migrate(&mut opts));
            assert_eq!(opts["api-server"], API);
            assert!(!migrate(&mut opts));
        }
        assert!(!migrate(&mut HashMap::new()));
        assert_eq!(api_default("other.example", LEGACY), None);
        assert_eq!(api_default("portable.liangdengyu.com:22116", ""), None);
        assert_eq!(api_default(HOST, "http://custom.example:12345"), None);
        assert_eq!(api_default(HOST, &format!("{LEGACY}/custom")), None);
    }
}
