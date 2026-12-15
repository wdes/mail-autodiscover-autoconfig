// Source: https://github.com/SergioBenitez/Rocket/issues/823#issuecomment-1157761369
use addr::parse_domain_name;
use rocket::http::Status;
use rocket::request::FromRequest;
use rocket::request::Outcome;
use rocket::Request;

pub struct HostHeader<'a> {
    pub host: &'a str,
    pub base_domain: String,
}

// Host names that the email clients build by prefixing the domain of the email address
const SERVICE_LABELS: [&str; 2] = ["autoconfig", "autodiscover"];

// autoconfig.dept.example.org -> dept.example.org
// Not for a registrable domain that has such a name (autoconfig.co.uk is not for co.uk)
fn strip_service_label(header: &str) -> Option<&str> {
    let (label, domain) = header.split_once('.')?;
    let is_service_label = SERVICE_LABELS
        .iter()
        .any(|service| label.eq_ignore_ascii_case(service));

    if is_service_label && parse_domain_name(domain).ok()?.root().is_some() {
        return Some(domain);
    }
    None
}

fn get_base_domain<'a>(header: &'a str) -> String {
    if let Some(domain) = strip_service_label(header) {
        return domain.to_string();
    }

    let parsed = &parse_domain_name(header);

    match parsed {
        Ok(h) => match h.root() {
            Some(d) => d.to_string(),
            None => header.to_string(),
        },
        _ => header.to_string(),
    }
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for HostHeader<'r> {
    type Error = String;

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let header_name: &str = match req.headers().contains("X-Forwarded-Host") {
            true => "X-Forwarded-Host",
            false => "Host",
        };

        match req.headers().get_one(header_name) {
            Some(h) => Outcome::Success(HostHeader {
                host: h,
                base_domain: get_base_domain(h),
            }),
            None => Outcome::Error((
                Status::UnprocessableEntity,
                "Missing a Host or X-Forwarded-Host header".to_string(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_base_domain() {
        assert_eq!("d", get_base_domain("d"));
        assert_eq!("d.tld", get_base_domain("d.tld"));
        assert_eq!("d.tld", get_base_domain("foo.d.tld"));
        assert_eq!("wdes.fr", get_base_domain("autoconfig.wdes.fr"));
    }

    #[test]
    fn test_get_base_domain_keeps_subdomains() {
        assert_eq!(
            "dept.example.org",
            get_base_domain("autoconfig.dept.example.org")
        );
        assert_eq!(
            "dept.example.org",
            get_base_domain("autodiscover.dept.example.org")
        );
        assert_eq!(
            "dept.example.org",
            get_base_domain("AutoDiscover.dept.example.org")
        );
        assert_eq!("example.co.uk", get_base_domain("autoconfig.example.co.uk"));
    }

    #[test]
    fn test_get_base_domain_other_hosts() {
        // Not a name built by an email client: the registrable domain
        assert_eq!("example.org", get_base_domain("mail.dept.example.org"));
        // The service label is the registrable domain itself
        assert_eq!("autoconfig.co.uk", get_base_domain("autoconfig.co.uk"));
        assert_eq!("autoconfig.org", get_base_domain("autoconfig.org"));
    }
}
