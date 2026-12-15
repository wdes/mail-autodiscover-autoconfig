use crate::host_header::HostHeader;
use crate::resources::DnsTxtResponse::DnsTxtResponse;
use crate::util::{get_config_for_domain, Config};
use rocket_dyn_templates::{context, Template};

#[get("/dns-zone")]
pub fn dns_txt_zone(host: HostHeader) -> DnsTxtResponse {
    let config: Config = get_config_for_domain(&host.base_domain);

    // See :https://developer.apple.com/business/documentation/Configuration-Profile-Reference.pdf
    DnsTxtResponse {
        domain: config.domain.to_string(),
        template: Template::render(
            "dns/zone.txt",
            context! {
                domain: config.domain,
                imap_hostname: config.imap_hostname,
                pop_hostname: config.pop_hostname,
                smtp_hostname: config.smtp_hostname,
            },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rocket::http::{Header, Status};
    use rocket::local::blocking::Client;
    use rocket_dyn_templates::Templating;

    #[test]
    fn test_dns_txt_zone() {
        temp_env::with_vars(
            vec![
                ("CUSTOM_DOMAINS", None),
                ("IMAP_HOSTNAME", Some("imap.custom.tld")),
                ("POP_HOSTNAME", Some("pop.custom.tld")),
                ("SMTP_HOSTNAME", Some("smtp.custom.tld")),
            ],
            || {
                let rocket = rocket::build()
                    .attach(Templating::new())
                    .mount("/", routes![dns_txt_zone]);
                let client = Client::tracked(rocket).unwrap();
                let response = client
                    .get("/dns-zone")
                    .header(Header::new("Host", "autoconfig.example.org"))
                    .dispatch();

                assert_eq!(Status::Ok, response.status());
                let zone = response.into_string().unwrap();
                assert!(zone.contains("_imaps._tcp.example.org.\tSRV\t0\t1\t993\timap.custom.tld."));
                assert!(zone.contains("_pop3s._tcp.example.org.\tSRV\t0\t1\t995\tpop.custom.tld."));
                assert!(zone
                    .contains("_submissions._tcp.example.org.\tSRV\t0\t1\t465\tsmtp.custom.tld."));
            },
        );
    }
}
