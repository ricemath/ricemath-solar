step "C library: parts list and pkg-config file"
cargo build --offline --locked --release -p ricemath-solar-capi
work=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-solar-capi "$work/capi.cdx.json"
test -s "$work/capi.cdx.json"
mkdir -p "$work/pkg/include" "$work/pkg/lib"
cp capi/include/*.h "$work/pkg/include/"
cp target/release/libricemath_solar_capi.so "$work/pkg/lib/"
python3 -I tools/c_pkg_config.py "$work/pkg" ricemath_solar_capi
PKG_CONFIG_PATH="$work/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_solar_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$work/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_solar_capi) \
  -o "$work/example"
LD_LIBRARY_PATH="$work/pkg/lib" "$work/example" > /dev/null
rm -rf "$work"
