use std::time::{Duration, SystemTime, UNIX_EPOCH};
use url::Url;

pub(crate) const REPOSITORY: &str = "imkerberos/nvim-gpui";
const UPDATE_CHECK_ENDPOINT_ENV: &str = "NVIM_GPUI_UPDATE_CHECK_ENDPOINT";
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Status {
    #[default]
    NeverChecked,
    Checking,
    UpToDate,
    Available {
        version: String,
        url: String,
    },
    Failed(String),
}

pub(crate) fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub(crate) fn is_due(last_checked: u64) -> bool {
    last_checked == 0 || unix_timestamp().saturating_sub(last_checked) >= CHECK_INTERVAL.as_secs()
}

#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    assets: Vec<serde::de::IgnoredAny>,
}

pub(crate) fn check_latest() -> Result<Status, String> {
    let endpoint = configured_endpoint()
        .unwrap_or_else(|| format!("https://api.github.com/repos/{REPOSITORY}/releases"));
    check_latest_with_endpoint(&endpoint)
}

fn check_latest_with_endpoint(endpoint: &str) -> Result<Status, String> {
    let response = reqwest::blocking::Client::builder()
        .user_agent(concat!("nvim-gpui/", env!("CARGO_PKG_VERSION")))
        .timeout(REQUEST_TIMEOUT)
        .build()
        .and_then(|client| client.get(endpoint).send())
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| error.without_url().to_string())?;
    let releases: Vec<Release> = serde_json::from_reader(std::io::BufReader::new(response))
        .map_err(|error| format!("invalid GitHub release response: {error}"))?;
    let release = releases
        .iter()
        .find(|r| !r.draft && !r.prerelease && !r.assets.is_empty())
        .ok_or_else(|| "no stable release with assets found".to_owned())?;
    status_for_tag(&release.tag_name)
}

fn configured_endpoint() -> Option<String> {
    std::env::var(UPDATE_CHECK_ENDPOINT_ENV)
        .ok()
        .map(|endpoint| endpoint.trim().to_owned())
        .filter(|endpoint| !endpoint.is_empty())
}

fn status_for_tag(tag: &str) -> Result<Status, String> {
    let version = tag.strip_prefix('v').unwrap_or(tag);
    let latest = semver::Version::parse(version)
        .map_err(|error| format!("GitHub returned invalid release tag {tag:?}: {error}"))?;
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION"))
        .expect("CARGO_PKG_VERSION must be valid SemVer");

    if latest > current {
        Ok(Status::Available {
            version: version.to_owned(),
            url: release_url(tag),
        })
    } else {
        Ok(Status::UpToDate)
    }
}

fn release_url(tag: &str) -> String {
    let mut url = Url::parse(&format!("https://github.com/{REPOSITORY}/releases/tag"))
        .expect("release URL base must be valid");
    url.path_segments_mut()
        .expect("GitHub release URL must support path segments")
        .push(tag);
    url.to_string()
}

#[cfg(test)]
mod tests {
    use super::{check_latest_with_endpoint, is_due, release_url, status_for_tag, Status};
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    fn newer_release_tag() -> String {
        let mut version = semver::Version::parse(env!("CARGO_PKG_VERSION"))
            .expect("package version should be valid SemVer");
        version.patch += 1;
        format!("v{version}")
    }

    #[test]
    fn detects_newer_stable_release() {
        let tag = newer_release_tag();
        let version = tag
            .strip_prefix('v')
            .expect("test tag should have a v prefix");
        assert_eq!(
            status_for_tag(&tag).expect("version should parse"),
            Status::Available {
                version: version.to_owned(),
                url: format!("https://github.com/imkerberos/nvim-gpui/releases/tag/{tag}"),
            }
        );
    }

    #[test]
    fn ignores_current_or_older_release() {
        assert_eq!(status_for_tag("v0.7.1").unwrap(), Status::UpToDate);
        assert_eq!(status_for_tag("v0.7.0").unwrap(), Status::UpToDate);
    }

    #[test]
    fn rejects_invalid_release_tag() {
        let error = status_for_tag("nightly").expect_err("invalid tag should fail");
        assert!(error.contains("invalid release tag"));
    }

    #[test]
    fn checks_at_most_once_per_day() {
        assert!(is_due(0));
        assert!(!is_due(super::unix_timestamp()));
    }

    #[test]
    fn release_url_escapes_tag_path_segments() {
        assert_eq!(
            release_url("release/0.7.2"),
            "https://github.com/imkerberos/nvim-gpui/releases/tag/release%2F0.7.2"
        );
    }

    #[test]
    fn endpoint_override_detects_newer_release() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test listener should bind");
        let address = listener
            .local_addr()
            .expect("test listener should have an address");
        let tag = newer_release_tag();
        let version = tag
            .strip_prefix('v')
            .expect("test tag should have a v prefix");
        let body = format!(
            r#"[
                {{"tag_name":"draft","draft":true,"prerelease":false,"assets":[{{}}]}},
                {{"tag_name":"nightly","prerelease":true,"assets":[{{}}]}},
                {{"tag_name":"empty","prerelease":false,"assets":[]}},
                {{"tag_name":"{tag}","prerelease":false,"assets":[{{"name":"test"}}]}}
            ]"#
        );
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("test server should accept");
            let mut request = [0; 1024];
            let bytes_read = stream
                .read(&mut request)
                .expect("test server should read the request");
            let request = String::from_utf8_lossy(&request[..bytes_read]);
            assert!(request.starts_with("GET /fake/releases HTTP/1.1"));
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream
                .write_all(response.as_bytes())
                .expect("test server should write the response");
        });
        let endpoint = format!("http://localhost:{}/fake/releases", address.port());

        let status = check_latest_with_endpoint(&endpoint)
            .expect("endpoint override should return a status");

        assert_eq!(
            status,
            Status::Available {
                version: version.to_owned(),
                url: format!("https://github.com/imkerberos/nvim-gpui/releases/tag/{tag}"),
            }
        );
        server.join().expect("test server should finish");
    }
}
