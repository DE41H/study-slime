use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    time::Duration,
};

use ureq::{
    Agent, Error,
    config::Config,
    http::Uri,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};

use crate::{library::LARGEST_RESOURCE, media_type};

const MOST_REDIRECTS: u32 = 5;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);

pub struct Download {
    pub media_type: String,
    pub content: Vec<u8>,
}

#[derive(Debug)]
struct PublicResolver(DefaultResolver);

impl Resolver for PublicResolver {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, Error> {
        let addresses = self.0.resolve(uri, config, timeout)?;
        if addresses.iter().all(|address| is_public(address.ip())) {
            Ok(addresses)
        } else {
            Err(Error::Other("it is not on the public internet".into()))
        }
    }
}

const fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => is_public_v6(address),
    }
}

const fn is_public_v4(address: Ipv4Addr) -> bool {
    !matches!(
        address.octets(),
        [0 | 10 | 127 | 224..=255, ..]
            | [100, 64..=127, ..]
            | [169, 254, ..]
            | [172, 16..=31, ..]
            | [192, 0, 0 | 2, _]
            | [192, 168, ..]
            | [198, 18 | 19, ..]
            | [198, 51, 100, _]
            | [203, 0, 113, _]
    )
}

const fn is_public_v6(address: Ipv6Addr) -> bool {
    match address.segments() {
        [0x2001, 0 | 0x0db8, ..] | [0x2002, ..] => false,
        [first, ..] => matches!(first, 0x2000..=0x3fff),
    }
}

pub fn fetch(url: &str) -> Result<Download, String> {
    let config = Agent::config_builder()
        .https_only(true)
        .proxy(None)
        .max_redirects(MOST_REDIRECTS)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .user_agent("StudySlime")
        .build();
    let agent = Agent::with_parts(
        config,
        DefaultConnector::default(),
        PublicResolver(DefaultResolver::default()),
    );
    let mut response = agent.get(url).call().map_err(|error| explain(&error))?;
    if !response.status().is_success() {
        return Err(explain(&Error::StatusCode(response.status().as_u16())));
    }
    let body = response.body_mut();
    let declared = body.mime_type().map(str::to_lowercase);
    let charset = body.charset().map(str::to_owned);
    let limit = u64::try_from(LARGEST_RESOURCE).map_err(|error| error.to_string())?;
    let content = body
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(|error| explain(&error))?;
    let address = url.parse::<Uri>().map_err(|error| error.to_string())?;
    Ok(Download {
        media_type: media_type::of_download(
            address.path(),
            declared.as_deref(),
            charset.as_deref(),
            &content,
        ),
        content,
    })
}

fn explain(error: &Error) -> String {
    let reason = match error {
        Error::RequireHttpsOnly(_) => "it must start with https://".to_owned(),
        Error::BadUri(_) | Error::Http(_) => "it is not a full https:// address".to_owned(),
        Error::StatusCode(status) => format!("the website answered with error {status}"),
        Error::HostNotFound => "there is no website there".to_owned(),
        Error::TooManyRedirects => "it redirects too many times".to_owned(),
        Error::BodyExceedsLimit(_) => "the file is larger than 50 MB".to_owned(),
        Error::Timeout(_) => "the website took too long".to_owned(),
        Error::Other(reason) => reason.to_string(),
        other => other.to_string(),
    };
    format!("That address can't be used: {reason}. Try a different one.")
}
