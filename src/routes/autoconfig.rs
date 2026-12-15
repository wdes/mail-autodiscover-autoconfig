use crate::host_header::HostHeader;
use crate::resources::AppleResponse::{AppleProfile, AppleResponse};
use crate::resources::AutoDiscoverJson::{AutoDiscoverJson, AutoDiscoverJsonError};
use crate::resources::AutoDiscoverXml::{
    AutoDiscoverXml, AutoDiscoverXmlError, AutoDiscoverXmlPayload,
};
use crate::signing::sign_profile;
use crate::util::{get_config_for_domain, Config};
use chrono::Local;
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket_dyn_templates::{context, Metadata, Template};
use std::env;

fn handle_mail_config_v11(host: HostHeader) -> AutoDiscoverXml {
    let config: Config = get_config_for_domain(&host.base_domain);
    AutoDiscoverXml {
        domain: config.domain.to_string(),
        template: Template::render(
            "xml/config-v1.1.xml",
            context! {
                domain: config.domain,
                display_name: config.display_name,
                imap_hostname: config.imap_hostname,
                pop_hostname: config.pop_hostname,
                smtp_hostname: config.smtp_hostname,
            },
        ),
    }
}

// Used by Maily (tested version: 1.0.0) (de.enough.enough_mail_app: https://github.com/Enough-Software/enough_mail/blob/v2.1.1/lib/src/private/util/discover_helper.dart#L34-L58)
// Used by KMail (tested version: 5.19.3 (21.12.3)) (https://github.com/KDE/kmail-account-wizard/blob/v21.12.3/src/ispdb/ispdb.cpp#L64-L90) (https://invent.kde.org/pim/kmail-account-wizard/-/blob/v21.12.3/src/ispdb/ispdb.cpp#L64-90)
// Used by Thunderbird (tested version: Thunderbird 91.10.0)
// Used by FairEmail (tested version: 1.1917) (https://github.com/M66B/FairEmail/blob/1.1917/app/src/main/java/eu/faircode/email/EmailProvider.java#L558)
// Used by Evolution on Ubuntu (tested version: 3.40.0-1) (/mail/config-v1.1.xml?emailaddress=EVOLUTIONUSER%40wdes.fr&emailmd5=46865a3ba18ca94e2c98f15b8cf14125) (https://gitlab.gnome.org/GNOME/evolution/-/blob/3.40.1/src/mail/e-mail-autoconfig.c#L514)
// Used by Spark Mail on Android (tested version: 2.11.8)
// Used by MailTime on Android (tested version: 2.5.4.0614)
// Used by ProfiMail on Android (tested version: 4.31.08) (https://www.lonelycatgames.com/apps/profimail)
// Used by K-9 Mail on Android (tested version: 6.709, since: 6.709)
#[get("/mail/config-v1.1.xml?<emailaddress>")]
#[allow(unused_variables)]
pub fn mail_config_v11(host: HostHeader, emailaddress: Option<&str>) -> AutoDiscoverXml {
    handle_mail_config_v11(host)
}

// Used by Android Nine (tested version: 4.9.4b) (com.ninefolders.hd3)
#[get("/v1.1/mail/config-v1.1.xml?<emailaddress>")]
#[allow(unused_variables)]
pub fn v11_mail_config_v11(host: HostHeader, emailaddress: Option<&str>) -> AutoDiscoverXml {
    handle_mail_config_v11(host)
}

#[get("/.well-known/autoconfig/mail/config-v1.1.xml?<emailaddress>")]
#[allow(unused_variables)]
pub fn well_known_mail_config_v11(host: HostHeader, emailaddress: Option<&str>) -> AutoDiscoverXml {
    handle_mail_config_v11(host)
}

// Used by Android Nine (tested version: 4.9.4b) (com.ninefolders.hd3)
// Used by Microsoft Outlook for Android (tested version: 4.2220.1)
// Used by Microsoft Office Pro Plus 2021 (tested version: 14326.20454 64 bits)

// Example: /autodiscover/autodiscover.json?Email=test%40wdes.fr&Protocol=ActiveSync&RedirectCount=1
// Example: /autodiscover/autodiscover.json?Email=test%40wdes.fr&Protocol=Autodiscoverv1&RedirectCount=1
#[get("/autodiscover/autodiscover.json?<Email>&<Protocol>&<RedirectCount>")]
#[allow(unused_variables)]
#[allow(non_snake_case)]
pub fn post_mail_autodiscover_microsoft_json(
    host: HostHeader,
    Email: Option<&str>,
    Protocol: Option<&str>,
    RedirectCount: Option<&str>,
) -> Result<Json<AutoDiscoverJson>, AutoDiscoverJsonError> {
    match Protocol {
        Some("AutodiscoverV1") => Ok(Json(AutoDiscoverJson {
            Protocol: "AutodiscoverV1".to_string(),
            Url: "https://".to_owned() + &host.host + "/Autodiscover/Autodiscover.xml",
        })),
        Some("Autodiscoverv1") => Ok(Json(AutoDiscoverJson {
            Protocol: "Autodiscoverv1".to_string(),
            Url: "https://".to_owned() + &host.host + "/Autodiscover/Autodiscover.xml",
        })),
        /*
        Some("ActiveSync") => Some(AutoDiscoverJson {
            Protocol: "ActiveSync".to_string(),
            Url: "https://".to_owned() + &host.host + "/Microsoft-Server-ActiveSync",
        }),*/
        _ => Err(AutoDiscoverJsonError {
            ErrorCode: "InvalidProtocol".to_string(),
            ErrorMessage:
                "The given protocol value is invalid. Supported values are \"AutodiscoverV1\" or \"Autodiscoverv1\"."
                    .to_string(),
        }),
    }
}

// Used by Microsoft Office 2009 (to be confirmed)
// Example: /autodiscover/autodiscover.json/v1.0/infos%40domain.tld?Protocol=ActiveSync&RedirectCount=1
#[get("/autodiscover/autodiscover.json/v1.0/infos?<Email>&<Protocol>&<RedirectCount>")]
#[allow(unused_variables)]
#[allow(non_snake_case)]
pub fn post_mail_autodiscover_microsoft_json_legacy(
    host: HostHeader,
    Email: Option<&str>,
    Protocol: Option<&str>,
    RedirectCount: Option<&str>,
) -> Result<Json<AutoDiscoverJson>, AutoDiscoverJsonError> {
    match Protocol {
        Some("AutodiscoverV1") => Ok(Json(AutoDiscoverJson {
            Protocol: "AutodiscoverV1".to_string(),
            Url: "https://".to_owned() + &host.host + "/Autodiscover/Autodiscover.xml",
        })),
        Some("Autodiscoverv1") => Ok(Json(AutoDiscoverJson {
            Protocol: "Autodiscoverv1".to_string(),
            Url: "https://".to_owned() + &host.host + "/Autodiscover/Autodiscover.xml",
        })),
        /*
        Some("ActiveSync") => Some(AutoDiscoverJson {
            Protocol: "ActiveSync".to_string(),
            Url: "https://".to_owned() + &host.host + "/Microsoft-Server-ActiveSync",
        }),*/
        _ => Err(AutoDiscoverJsonError {
            ErrorCode: "InvalidProtocol".to_string(),
            ErrorMessage:
                "The given protocol value is invalid. Supported values are \"AutodiscoverV1\" or \"Autodiscoverv1\"."
                    .to_string(),
        }),
    }
}

fn autodiscover_microsoft(
    host: HostHeader,
    payload: Option<AutoDiscoverXmlPayload>,
) -> Result<AutoDiscoverXml, AutoDiscoverXmlError> {
    let config: Config = get_config_for_domain(&host.base_domain);
    // TODO: http://schemas.microsoft.com/exchange/autodiscover/mobilesync/responseschema/2006
    match payload {
        Some(p) => match p.Request.AcceptableResponseSchema.as_str() {
            "http://schemas.microsoft.com/exchange/autodiscover/outlook/responseschema/2006a" => {
                Ok(AutoDiscoverXml {
                    domain: config.domain.to_string(),
                    template: Template::render(
                        "xml/autodiscover.xml",
                        context! {
                            domain: config.domain,
                            display_name: config.display_name,
                            imap_hostname: config.imap_hostname,
                            pop_hostname: config.pop_hostname,
                            smtp_hostname: config.smtp_hostname,
                        },
                    ),
                })
            }
            _ => {
                let date = Local::now();
                Err(AutoDiscoverXmlError {
                    template: Template::render(
                        "xml/autodiscover-error.xml",
                        context! {
                            time: date.format("%H:%M:%S").to_string(),
                            id: date.format("%s").to_string(),
                        },
                    ),
                })
            }
        },
        None => Ok(AutoDiscoverXml {
            domain: config.domain.to_string(),
            template: Template::render(
                "xml/autodiscover.xml",
                context! {
                    domain: config.domain,
                    display_name: config.display_name,
                    imap_hostname: config.imap_hostname,
                    pop_hostname: config.pop_hostname,
                    smtp_hostname: config.smtp_hostname,
                },
            ),
        }),
    }
}

// Used by Android MyMail (tested version: 14.26.0.37052) (com.my.mail)
// Used by Android Spike Email (tested version: 3.5.7.0) (com.pingapp.app)
// Used by Microsoft Outlook for Android (tested version: 4.2220.1)
// Used by Microsoft Office Pro Plus 2013 (tested version: 15.0.5399.1000 64 bits)
// Used by Microsoft Office Pro Plus 2021 (tested version: 14326.20454 64 bits)
#[get("/autodiscover/autodiscover.xml")]
pub fn mail_autodiscover_microsoft(
    host: HostHeader,
) -> Result<AutoDiscoverXml, AutoDiscoverXmlError> {
    autodiscover_microsoft(host, None)
}

#[get("/Autodiscover/Autodiscover.xml")]
pub fn mail_autodiscover_microsoft_case(
    host: HostHeader,
) -> Result<AutoDiscoverXml, AutoDiscoverXmlError> {
    autodiscover_microsoft(host, None)
}

#[get("/AutoDiscover/AutoDiscover.xml")]
pub fn mail_autodiscover_microsoft_camel_case(
    host: HostHeader,
) -> Result<AutoDiscoverXml, AutoDiscoverXmlError> {
    autodiscover_microsoft(host, None)
}

// Used by Thunderbird (tested version: 91.10.0)
// Used by Microsoft Outlook for Android (tested version: 4.2220.1)
// Used by Microsoft Office Pro Plus 2013 (tested version: 15.0.5399.1000 64 bits)
// Used by Microsoft Office Pro Plus 2021 (tested version: 14326.20454 64 bits)
// Used by Microsoft Office 2009 (to be confirmed)
#[post("/autodiscover/autodiscover.xml", data = "<payload>")]
pub fn post_mail_autodiscover_microsoft(
    host: HostHeader,
    payload: AutoDiscoverXmlPayload,
) -> Result<AutoDiscoverXml, AutoDiscoverXmlError> {
    autodiscover_microsoft(host, Some(payload))
}

#[post("/Autodiscover/Autodiscover.xml", data = "<payload>")]
pub fn post_mail_autodiscover_microsoft_case(
    host: HostHeader,
    payload: AutoDiscoverXmlPayload,
) -> Result<AutoDiscoverXml, AutoDiscoverXmlError> {
    autodiscover_microsoft(host, Some(payload))
}

#[post("/AutoDiscover/AutoDiscover.xml", data = "<payload>")]
pub fn post_mail_autodiscover_microsoft_camel_case(
    host: HostHeader,
    payload: AutoDiscoverXmlPayload,
) -> Result<AutoDiscoverXml, AutoDiscoverXmlError> {
    autodiscover_microsoft(host, Some(payload))
}

// iOS / Apple Mail (/email.mobileconfig?email=username@domain.com or /email.mobileconfig?email=username)
#[get("/email.mobileconfig?<email>")]
pub async fn mail_autodiscover_apple_mobileconfig(
    host: HostHeader<'_>,
    email: &str,
    templates: Metadata<'_>,
) -> Result<AppleResponse, Status> {
    let config: Config = get_config_for_domain(&host.base_domain);
    let mail_uuid: String = env::var("APPLE_MAIL_UUID").expect("APPLE_MAIL_UUID must be set");
    let profile_uuid: String =
        env::var("APPLE_PROFILE_UUID").expect("APPLE_PROFILE_UUID must be set");

    // See :https://developer.apple.com/business/documentation/Configuration-Profile-Reference.pdf
    let (_, xml) = templates
        .render(
            "xml/email_mobileconfig",
            context! {
                domain: config.domain,
                display_name: config.display_name,
                imap_hostname: config.imap_hostname,
                pop_hostname: config.pop_hostname,
                smtp_hostname: config.smtp_hostname,
                email_address: email,
                username: email,
                mail_uuid: mail_uuid,
                profile_uuid: profile_uuid,
            },
        )
        .ok_or(Status::InternalServerError)?;

    Ok(AppleResponse {
        domain: config.domain.to_string(),
        profile: match sign_profile(&xml).await {
            Some(signed) => AppleProfile::Signed(signed),
            None => AppleProfile::Plain(xml),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signing::tests::TestCerts;
    use rocket::http::Header;
    use rocket::local::blocking::Client;
    use rocket_dyn_templates::Templating;

    #[test]
    fn test_apple_mobileconfig_escapes_email() {
        temp_env::with_vars(
            vec![
                ("CUSTOM_DOMAINS", None),
                ("IMAP_HOSTNAME", Some("imap.custom.tld")),
                ("POP_HOSTNAME", Some("pop.custom.tld")),
                ("SMTP_HOSTNAME", Some("smtp.custom.tld")),
                ("APPLE_MAIL_UUID", Some("mail-uuid")),
                ("APPLE_PROFILE_UUID", Some("profile-uuid")),
                ("SIGN_CERT", None),
                ("SIGN_KEY", None),
                ("SIGN_CHAIN", None),
            ],
            || {
                let rocket = rocket::build()
                    .attach(Templating::new())
                    .mount("/", routes![mail_autodiscover_apple_mobileconfig]);
                let client = Client::tracked(rocket).unwrap();
                let get = |uri: &'static str| {
                    let response = client
                        .get(uri)
                        .header(Header::new("Host", "autoconfig.example.org"))
                        .dispatch();
                    assert_eq!(Status::Ok, response.status());
                    response.into_string().unwrap()
                };

                // user@example.org
                let profile = get("/email.mobileconfig?email=user%40example.org");
                assert_eq!(
                    3,
                    profile.matches("<string>user@example.org</string>").count()
                );

                // a</string><key>Injected</key><string>b&c
                let profile = get("/email.mobileconfig?email=a%3C%2Fstring%3E%3Ckey%3EInjected%3C%2Fkey%3E%3Cstring%3Eb%26c");
                assert!(!profile.contains("<key>Injected</key>"));
                assert!(profile.contains("&lt;key&gt;Injected&lt;"));
                assert!(profile.contains("b&amp;c</string>"));
            },
        );
    }

    #[test]
    fn test_apple_mobileconfig_escapes_host() {
        let (_, profile) = get_apple_profile("a</string><key>Injected</key>.tld", None, None);
        let profile = String::from_utf8(profile).unwrap();
        assert!(!profile.contains("<key>Injected</key>"));
        assert!(profile.contains("&lt;key&gt;Injected&lt;"));
    }

    #[test]
    fn test_apple_mobileconfig_signed() {
        let certs = TestCerts::new("route");
        let host = "autoconfig.example.org";
        let (plain_type, plain) = get_apple_profile(host, None, None);
        assert_eq!(
            "application/x-apple-aspen-config; charset=utf-8",
            plain_type
        );
        assert!(plain.starts_with(b"<?xml"));

        let cert = certs.path("fullchain.pem");
        let (signed_type, signed) =
            get_apple_profile(host, Some(&cert), Some(&certs.path("privkey.pem")));
        assert_eq!("application/x-apple-aspen-config", signed_type);
        assert_eq!(plain, certs.verify(&signed));

        // Not signed when the signature fails or when the configuration is not complete
        let unsigned = (plain_type, plain);
        let missing = certs.path("missing.pem");
        assert_eq!(
            unsigned,
            get_apple_profile(host, Some(&cert), Some(&missing))
        );
        assert_eq!(unsigned, get_apple_profile(host, Some(&cert), None));
    }

    // Returns the content type and the body
    fn get_apple_profile(host: &str, cert: Option<&str>, key: Option<&str>) -> (String, Vec<u8>) {
        temp_env::with_vars(
            vec![
                ("CUSTOM_DOMAINS", None),
                ("IMAP_HOSTNAME", Some("imap.custom.tld")),
                ("POP_HOSTNAME", Some("pop.custom.tld")),
                ("SMTP_HOSTNAME", Some("smtp.custom.tld")),
                ("APPLE_MAIL_UUID", Some("mail-uuid")),
                ("APPLE_PROFILE_UUID", Some("profile-uuid")),
                ("SIGN_CERT", cert),
                ("SIGN_KEY", key),
                ("SIGN_CHAIN", None),
            ],
            || {
                let rocket = rocket::build()
                    .attach(Templating::new())
                    .mount("/", routes![mail_autodiscover_apple_mobileconfig]);
                let client = Client::tracked(rocket).unwrap();
                let response = client
                    .get("/email.mobileconfig?email=user%40example.org")
                    .header(Header::new("Host", host.to_string()))
                    .dispatch();
                assert_eq!(Status::Ok, response.status());
                let content_type = response.headers().get_one("Content-Type").unwrap();
                (content_type.to_string(), response.into_bytes().unwrap())
            },
        )
    }

    #[test]
    fn test_get_config_for_domain() {
        temp_env::with_vars(
            vec![
                ("CUSTOM_DOMAINS", Some("foo.tld")),
                ("IMAP_HOSTNAME", Some("imap.foo.tld")),
                ("POP_HOSTNAME", Some("pop.example.tld")),
                ("SMTP_HOSTNAME", Some("smtp.domain.tld")),
            ],
            || {
                assert_eq!(
                    Config {
                        domain: "foo.tld",
                        display_name: "foo.tld Mail".to_string(),
                        imap_hostname: "imap.foo.tld".to_string(),
                        pop_hostname: "pop.foo.tld".to_string(),
                        smtp_hostname: "smtp.foo.tld".to_string(),
                    },
                    get_config_for_domain("foo.tld")
                );
            },
        );
        temp_env::with_vars(
            vec![
                ("CUSTOM_DOMAINS", Some("foo.bar")),
                ("IMAP_HOSTNAME", Some("imap.custom.tld")),
                ("POP_HOSTNAME", Some("pop.example.tld")),
                ("SMTP_HOSTNAME", Some("smtp.domain.tld")),
            ],
            || {
                assert_eq!(
                    Config {
                        domain: "foo.tld",
                        display_name: "foo.tld Mail".to_string(),
                        imap_hostname: "imap.custom.tld".to_string(),
                        pop_hostname: "pop.example.tld".to_string(),
                        smtp_hostname: "smtp.domain.tld".to_string(),
                    },
                    get_config_for_domain("foo.tld")
                );
            },
        );
        temp_env::with_vars(
            vec![
                ("IMAP_HOSTNAME", Some("imap.custom.tld")),
                ("POP_HOSTNAME", Some("pop.example.tld")),
                ("SMTP_HOSTNAME", Some("smtp.domain.tld")),
            ],
            || {
                assert_eq!(
                    Config {
                        domain: "foo.tld",
                        display_name: "foo.tld Mail".to_string(),
                        imap_hostname: "imap.custom.tld".to_string(),
                        pop_hostname: "pop.example.tld".to_string(),
                        smtp_hostname: "smtp.domain.tld".to_string(),
                    },
                    get_config_for_domain("foo.tld")
                );
            },
        );
    }
}
