import { $ } from "bun"
import { package as app } from "../Cargo.toml"

await $`cargo build --locked --release`
const root = "Stickers.app/Contents"
await $`mkdir -p ${root}/MacOS`
await $`install -m 755 target/release/stickers ${root}/MacOS/Stickers`
await $`strip -x ${root}/MacOS/Stickers`
await Bun.write(`${root}/Info.plist`, `<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Stickers</string>
<key>CFBundleExecutable</key><string>Stickers</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIdentifier</key><string>local.zane.stickers</string>
<key>CFBundleVersion</key><string>${app.version}</string>
<key>CFBundleShortVersionString</key><string>${app.version}</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>`)
await $`codesign --force --sign - Stickers.app`
await $`codesign --verify --strict Stickers.app`
