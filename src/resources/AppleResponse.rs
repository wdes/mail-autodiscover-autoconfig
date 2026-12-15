use rocket::request::Request;
use rocket::response::{self, Responder, Response};

pub enum AppleProfile {
    // The XML
    Plain(String),
    // The XML in a DER encoded CMS/PKCS#7 SignedData
    Signed(Vec<u8>),
}

pub struct AppleResponse {
    pub profile: AppleProfile,
    pub domain: String,
}

impl<'r, 'o: 'r> Responder<'r, 'o> for AppleResponse {
    fn respond_to(self, req: &'r Request<'_>) -> response::Result<'o> {
        let (response, content_type) = match self.profile {
            AppleProfile::Plain(xml) => (
                xml.respond_to(req)?,
                "application/x-apple-aspen-config; charset=utf-8",
            ),
            AppleProfile::Signed(der) => (der.respond_to(req)?, "application/x-apple-aspen-config"),
        };
        Response::build_from(response)
            .raw_header("Content-Type", content_type)
            .raw_header(
                "Content-Disposition",
                "attachment; filename=\"".to_owned() + &self.domain + ".mobileconfig\"",
            )
            .ok()
    }
}
