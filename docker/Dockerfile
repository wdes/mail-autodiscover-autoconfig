FROM alpine:3.24 AS cargo-deps

ENV VERGEN_GIT_SHA="unknown" \
    VERGEN_GIT_BRANCH="unknown"
RUN apk add --no-cache abuild cargo cargo-auditable

WORKDIR /workspace/mail-autodiscover-autoconfig
COPY Cargo.toml Cargo.lock ./
COPY src/build.rs src/build.rs
RUN mkdir -p src \
    && echo 'fn main() {}' > src/main.rs \
    && . /usr/share/abuild/default.conf \
    && cargo fetch --locked \
    && cargo auditable build --release --frozen

FROM alpine:3.24 as build-env

RUN apk add --no-cache --update alpine-sdk cargo cargo-auditable

WORKDIR /workspace/mail-autodiscover-autoconfig
COPY --from=cargo-deps /root/.cargo /root/.cargo
COPY --from=cargo-deps /workspace/mail-autodiscover-autoconfig/target /workspace/mail-autodiscover-autoconfig/target
COPY . ./
ENV VERGEN_GIT_SHA="unknown" \
    VERGEN_GIT_BRANCH="unknown" \
    CARGO_HOME="/root/.cargo" \
    CARGO_TARGET_DIR="/workspace/mail-autodiscover-autoconfig/target"
RUN abuild-keygen -a -n \
    && cp /root/.abuild/*.rsa.pub /etc/apk/keys/ \
    && abuild -F -P /workspace/packages

FROM alpine:3.24 as runtime

ARG VCS_REF
ARG BUILD_DATE
ARG RELEASE_VERSION

# Metadata
LABEL org.label-schema.vendor="Wdes" \
    org.label-schema.url="https://github.com/wdes/mail-autodiscover-autoconfig#readme" \
    org.label-schema.name="mail-autodiscover-autoconfig" \
    org.label-schema.description="A docker image to deploy to have a dynamic autodiscover XML and autoconfig XML host. Supports Outlook, Thunderbird, Apple, some Android apps, and more.." \
    org.label-schema.version=${RELEASE_VERSION} \
    org.label-schema.vcs-url="https://github.com/wdes/mail-autodiscover-autoconfig.git" \
    org.label-schema.vcs-ref=${VCS_REF} \
    org.label-schema.build-date=${BUILD_DATE} \
    org.label-schema.docker.schema-version="1.0" \
    \
    com.docker.extension.publisher-url="https://github.com/wdes" \
    \
    org.opencontainers.image.title="Docker autodiscover, autoconfig web server" \
    org.opencontainers.image.description="A docker image to deploy to have a dynamic autodiscover XML and autoconfig XML host. Supports Outlook, Thunderbird, Apple, some Android apps, and more.." \
    org.opencontainers.image.authors="williamdes@wdes.fr" \
    org.opencontainers.image.url="https://github.com/wdes/mail-autodiscover-autoconfig#readme" \
    org.opencontainers.image.documentation="https://github.com/wdes/mail-autodiscover-autoconfig#readme" \
    org.opencontainers.image.source="https://github.com/wdes/mail-autodiscover-autoconfig" \
    org.opencontainers.image.vendor="Wdes" \
    org.opencontainers.image.licenses="MPL-2.0" \
    org.opencontainers.image.created=${BUILD_DATE} \
    org.opencontainers.image.version=${RELEASE_VERSION} \
    org.opencontainers.image.revision=${VCS_REF} \
    org.opencontainers.image.ref.name="latest"

# openssl: the command is used to sign the Apple profiles
# https://github.com/mischov/meeseeks/issues/98#issuecomment-636615680
RUN apk add --no-cache --update openssl libgcc

ENV ROCKET_TEMPLATE_DIR="/usr/lib/mail-autodiscover-autoconfig/templates"
COPY --from=build-env /workspace/packages/workspace/*/mail-autodiscover-autoconfig-*.apk /tmp/
RUN apk add --no-cache --allow-untrusted --force-non-repository /tmp/mail-autodiscover-autoconfig-*.apk \
    && rm -f /tmp/mail-autodiscover-autoconfig-*.apk

ENTRYPOINT [ "mail-autodiscover-autoconfig" ]
