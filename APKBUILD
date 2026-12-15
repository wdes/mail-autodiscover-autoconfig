# Contributor: William Desportes <williamdes@wdes.fr>
# Maintainer: William Desportes <williamdes@wdes.fr>
pkgname=mail-autodiscover-autoconfig
pkgver="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "${startdir:-.}/Cargo.toml" | head -n 1)"
pkgrel=0
pkgdesc="Dynamic autodiscover XML and autoconfig XML web server"
url="https://github.com/wdes/mail-autodiscover-autoconfig"
arch="all"
license="MPL-2.0"
# The openssl command signs the Apple profiles
depends="openssl"
makedepends="cargo cargo-auditable"
checkdepends="openssl"
options="net"
source=""
builddir="$startdir"

srcdir="${TMPDIR:-/tmp}/$pkgname-srcdir"
pkgbasedir="${TMPDIR:-/tmp}/$pkgname-pkgdir"
tmpdir="${TMPDIR:-/tmp}/$pkgname-tmpdir"

export VERGEN_GIT_SHA="unknown"
export VERGEN_GIT_BRANCH="unknown"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$tmpdir/target}"

prepare() {
	default_prepare

	cargo fetch --target="$CTARGET" --locked
}

build() {
	cargo auditable build --release --frozen
}

check() {
	cargo auditable test --release --frozen
}

package() {
	install -Dm755 "$CARGO_TARGET_DIR/release/$pkgname" -t "$pkgdir"/usr/bin
	install -d "$pkgdir"/usr/lib/$pkgname
	cp -r templates "$pkgdir"/usr/lib/$pkgname/templates
	install -Dm644 LICENSE -t "$pkgdir"/usr/share/licenses/$pkgname
}
