step "crate package"
patch_path="$PWD/vendor/generated/num-core"
cargo package --locked --offline --no-verify --allow-dirty --config "patch.crates-io.ricemath-core.path='$patch_path'"
work=$(mktemp -d)
tar -xzf target/package/ricemath-solar-*.crate -C "$work"
(
  cd "$work"/ricemath-solar-*/
  CARGO_TARGET_DIR="$work/target" cargo test --offline --locked --config "patch.crates-io.ricemath-core.path='$patch_path'"
)
rm -rf "$work"
