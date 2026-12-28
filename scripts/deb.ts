import { $ } from "bun"
import { package as app } from "../Cargo.toml"

await $`cargo build --locked --release`
const root = "target/deb/pkg"
await $`install -Dm755 target/release/stickers ${root}/usr/bin/stickers`
await $`install -Dm644 packaging/stickers.desktop ${root}/usr/share/applications/stickers.desktop`
await Bun.write("target/deb/debian/control", "Source: stickers\n")
const deps = await $`dpkg-shlibdeps -O pkg/usr/bin/stickers`.cwd("target/deb").text()
const arch = (await $`dpkg --print-architecture`.text()).trim()
await Bun.write(`${root}/DEBIAN/control`, `Package: stickers
Version: ${app.version}
Architecture: ${arch}
Maintainer: xvin-zr <88776909+xvin-zr@users.noreply.github.com>
Section: utils
Priority: optional
Depends: ${deps.trim().replace(/^shlibs:Depends=/, "")}, libvulkan1, libwayland-client0, libx11-6, libxcursor1, libxi6, libxrandr2, libxkbcommon-x11-0
Description: Desktop sticky notes with Markdown highlighting
`)
const output = Bun.argv[2] ?? `target/stickers_${app.version}_${arch}.deb`
const symbols = await $`objdump -T target/release/stickers`.text()
const tooNew = [...symbols.matchAll(/GLIBC_(\d+)\.(\d+)/g)].some(
  ([, major, minor]) => Number(major) > 2 || (Number(major) === 2 && Number(minor) > 28),
)
if (tooNew) throw new Error("stickers requires a glibc newer than 2.28")
await $`dpkg-deb --build --root-owner-group -Zxz ${root} ${output}`
