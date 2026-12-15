# Wdes Mail AutoDiscover-AutoConfig

[![dependency status](https://deps.rs/repo/github/wdes/mail-autodiscover-autoconfig/status.svg)](https://deps.rs/repo/github/wdes/mail-autodiscover-autoconfig)
[![Build and test rust code](https://github.com/wdes/mail-autodiscover-autoconfig/actions/workflows/rust.yml/badge.svg)](https://github.com/wdes/mail-autodiscover-autoconfig/actions/workflows/rust.yml)
![maintenance-status](https://img.shields.io/badge/maintenance-passively--maintained-yellowgreen.svg)

## Support

- Thunderbird
- Microsoft Outlook
- Apple MacOS
- Apple iOS

## Inspiration

- [mailcow's autodiscover-json.php](https://github.com/mailcow/mailcow-dockerized/blob/master/data/web/autodiscover-json.php)
- [Monogramm's autodiscover-email-settings Node project](https://github.com/Monogramm/autodiscover-email-settings)
- [Wicloz's EmailAutoConfig templates](https://github.com/Wicloz/EmailAutoConfig/tree/8e02dbd6dca7edfd748802028ba711289a7fe1a5/templates)
- [Mailu's logic for AcceptableResponseSchema](https://github.com/Mailu/Mailu/blob/c15e4e6015592735fa6f730af72b8332e93ae672/core/admin/mailu/internal/views/autoconfig.py#L55-L91)
- [hmlkao's php-autodiscover for Apps to test](https://github.com/hmlkao/php-autodiscover#readme)
- [StephanvanSchaik's automail project written in Rust](https://github.com/StephanvanSchaik/automail)

## Tested email clients

| Email client | Tested version |
| ------------ | -------------- |
| [Apple MacOS Monterey](https://www.apple.com/fr/macos/monterey/) on Apple Mail | MacOS: 12.2, Mail: 15.0 (3693.60.0.1.1) |
| [Thunderbird](https://www.thunderbird.net/) | 91.10.0 |
| [Evolution on Ubuntu](https://wiki.gnome.org/Apps/Evolution/) | [3.40.0](https://gitlab.gnome.org/GNOME/evolution/-/tree/3.40.0/) |
| [KMail on Ubuntu](https://userbase.kde.org/KMail) | 5.19.3 (21.12.3) |
| [Microsoft Office Pro Plus 2013](https://wikipedia.org/wiki/Microsoft_Office_2013) | 15.0.5399.1000 64 bits |
| [Microsoft Office Pro Plus 2021](https://wikipedia.org/wiki/Microsoft_Office_2013) <br> *[_You need to disable Office 365 setup and adjust the config manually_](https://github.com/smartlyway/email-autoconfig-php/issues/2) | 14326.204454 64 bits |

### Mobile email clients

| Email client | Tested version |
| ------------ | -------------- |
| [Apple iOS 15.6.1](https://support.apple.com/en-us/HT213412) | iOS: 15.6.1 |
| [FairEmail](https://github.com/M66B/FairEmail) | 1.1917 |
| [K-9 Mail since 6.709](https://github.com/thundernest/k-9#readme) | [6.709](https://github.com/thundernest/k-9/releases/tag/6.709) |
| [Android Nine](https://www.9folders.com/en/index.html) | [4.9.4b](https://play.google.com/store/apps/details?id=com.ninefolders.hd3) |
| [Spark Mail on Android](https://sparkmailapp.com/) | 2.11.8 |
| [MailTime on Android](https://mailtime.com/) | 2.5.4.0614 |
| [Maily on Android](https://github.com/Enough-Software/enough_mail_app#readme) | [1.0.0](https://play.google.com/store/apps/details?id=de.enough.enough_mail_app) |
| [ProfiMail on Android](https://www.lonelycatgames.com/apps/profimail) | 4.31.08 |

## Usage

Pull the [image](https://hub.docker.com/r/wdes/mail-autodiscover-autoconfig): `docker pull wdes/mail-autodiscover-autoconfig`

Save this `docker-compose.yml` file and adjust it for your needs.

```yml
version: "3"

services:
    mail-autodiscover-autoconfig:
        image: wdes/mail-autodiscover-autoconfig:latest
        mem_limit: 120M
        mem_reservation: 50M
        restart: on-failure:40
        ports:
            - "8088:80"
        environment:
            ROCKET_PROFILE: production
            ROCKET_ADDRESS: "0.0.0.0"
            ROCKET_PORT: "80"
            # https://www.uuidgenerator.net/
            # Re-generate the two UUIDs below
            APPLE_MAIL_UUID: ff83a13b-c4e6-41c5-bf54-0a244bb3bf5d
            APPLE_PROFILE_UUID: b8e39daa-64a3-4928-bb86-cb4b551fdd57
            # CUSTOM_DOMAINS: foo.tld
            # (optional: CUSTOM_DOMAINS) List of domains that will use {imap,pop,smtp}.domain.tld instead of the hosts below
            IMAP_HOSTNAME: imap.mails.provider.tld
            POP_HOSTNAME: pop.mails.provider.tld
            SMTP_HOSTNAME: smtp.mails.provider.tld
            # (optional) Sign the Apple profile, see "Sign the Apple profile"
            # SIGN_CERT: /etc/letsencrypt/live/domain.tld/fullchain.pem
            # SIGN_KEY: /etc/letsencrypt/live/domain.tld/privkey.pem
        # volumes:
        #     - /etc/letsencrypt:/etc/letsencrypt:ro
```

### Install on Apple

- Browse `https://autoconfig.<domain>.<tld>/apple` or directly `https://autoconfig.<domain>.<tld>/email.mobileconfig?email=<username>@<domain>.<tld>`
- Fill and submit the form, the profile downloads itself
- Click on it, it says to go to system settings to enable it
- Go to system settings, then "Profiles" or "Downloaded Profiles"
- Click install on the profile, enter your password
- You can go back to your Mail app, the email configured

### Sign the Apple profile

By default the profile is not signed, and Apple devices show it as such. To sign it, set these variables to the paths of PEM files:

| Variable | Content |
| -------- | ------- |
| `SIGN_CERT` | The certificate. The file can also contain the intermediate certificates after it (`fullchain.pem`, `tls.crt`). |
| `SIGN_KEY` | The private key of the certificate, without a passphrase. |
| `SIGN_CHAIN` | Optional: the intermediate certificates, when `SIGN_CERT` does not contain them (`chain.pem`). |

- The profile is sent as a DER encoded CMS/PKCS#7 SignedData.
- The certificate has to be issued by an authority that the devices trust, and the intermediate certificates have to be included.
- If the variables are not set, or if the signature fails, the profile is sent without a signature. The reason of a failure is in the logs.
- The logs show at startup if signing works: `Apple profile signing: enabled`.
- The files are read for each profile: there is no need to restart after a certificate renewal.
- The Docker image has all that is needed. Only if you run the binary without Docker, install the `openssl` command on your system.

#### Docker with Let's Encrypt

```yml
        environment:
            SIGN_CERT: /etc/letsencrypt/live/domain.tld/fullchain.pem
            SIGN_KEY: /etc/letsencrypt/live/domain.tld/privkey.pem
        volumes:
            - /etc/letsencrypt:/etc/letsencrypt:ro
```

Mount all of `/etc/letsencrypt`: the files in `live` are links to the ones in `archive`.

#### Kubernetes

Mount the existing TLS secret (the one of your Ingress or from cert-manager, for example) and set the paths in the ConfigMap:

```yml
apiVersion: v1
kind: ConfigMap
metadata:
    name: mail-autodiscover-autoconfig
data:
    ROCKET_PROFILE: production
    ROCKET_ADDRESS: "0.0.0.0"
    ROCKET_PORT: "80"
    # Re-generate the two UUIDs below
    APPLE_MAIL_UUID: ff83a13b-c4e6-41c5-bf54-0a244bb3bf5d
    APPLE_PROFILE_UUID: b8e39daa-64a3-4928-bb86-cb4b551fdd57
    IMAP_HOSTNAME: imap.mails.provider.tld
    POP_HOSTNAME: pop.mails.provider.tld
    SMTP_HOSTNAME: smtp.mails.provider.tld
    SIGN_CERT: /etc/sign/tls.crt
    SIGN_KEY: /etc/sign/tls.key
---
apiVersion: apps/v1
kind: Deployment
metadata:
    name: mail-autodiscover-autoconfig
spec:
    selector:
        matchLabels:
            app: mail-autodiscover-autoconfig
    template:
        metadata:
            labels:
                app: mail-autodiscover-autoconfig
        spec:
            containers:
                - name: mail-autodiscover-autoconfig
                  image: wdes/mail-autodiscover-autoconfig:latest
                  ports:
                      - containerPort: 80
                  envFrom:
                      - configMapRef:
                            name: mail-autodiscover-autoconfig
                  volumeMounts:
                      - name: sign
                        mountPath: /etc/sign
                        readOnly: true
            volumes:
                - name: sign
                  secret:
                      # An existing secret of type kubernetes.io/tls, in the same namespace
                      secretName: domain-tld-tls
```

Do not mount the files with `subPath`: they would not be updated after a renewal.

### Technical compilation aspects

You can disable some of the default features. For now the default features are:

- `apple` (This feature contains the web UI route and the mobile config route)
- `dns` (This feature adds a DNS txt route to obtain your ideal DNS config)

## TODO

- [ ] [Merge the Apple code with StephanvanSchaik's automail](https://github.com/StephanvanSchaik/automail), [ref: StephanvanSchaik/automail#1](https://github.com/StephanvanSchaik/automail/issues/1).
- [ ] Test `// Used by Microsoft Office 2009 (to be confirmed)` and adjust the code comments.
