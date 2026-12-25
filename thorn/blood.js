// Prebuilt Blood 0.0.22 toolchain recipe for Thorn.
// Uses `requires: []` so Thorn preserves the upstream ELF binary untouched
// (patching ELF sections invalidates Blood 0.0.22's K2 std-store manifest check).
const version = "0.0.22"
const archMap = {
  "linux-amd64": "linux-x86_64",
  "linux-arm64": "linux-arm64",
  "darwin-arm64": "macos-arm64",
}
const arch = archMap[thorn.platform]
if (!arch) {
  throw new Error(`blood ${version} Thorn recipe does not support ${thorn.platform}`)
}

const release = `https://github.com/anomalyco/blood/releases/download/v${version}`

export default thorn.build({
  name: "blood",
  version,
  requires: [],
  source: {
    url: `${release}/blood-${version}-${arch}.tar.gz`,
    checksums: `${release}/SHA256SUMS.txt`,
    strip: 0,
  },
  script: `
    mkdir -p "$out/bin" "$out/lib/blood" "$out/share/licenses/blood"
    for f in blood blood-dev std-store share README.md THIRD-PARTY-NOTICES.md; do
      if [ -e "$f" ]; then cp -R "$f" "$out/lib/blood/"; fi
    done
    test -x "$out/lib/blood/blood"
    test -s "$out/lib/blood/std-store/sysroot.k2"
    if [ -f LICENSE ]; then cp LICENSE "$out/share/licenses/blood/"; fi
    if [ -f UNICODE-LICENSE.txt ]; then cp UNICODE-LICENSE.txt "$out/share/licenses/blood/"; fi
    ln -s ../lib/blood/blood "$out/bin/blood"
  `,
})
