import { strict as assert } from "node:assert"
import { mkdtempSync } from "node:fs"

const home = mkdtempSync(`${process.cwd()}/target/check-`)
const data = `${home}/Library/Application Support/Stickers`
const note = "# 今日计划\n\n- [ ] 买咖啡\n- [x] 看完 **Rune** 文档\n\n> 明天下午三点开会\n\n运行 `cargo run` 后检查窗口。\n"
async function run(name: string, actions: object[]) {
  const events = actions.map((action, i) => ({ t: (i + 1) / 10, ...action }))
  const script = `${home}/${name}.json`
  await Bun.write(script, JSON.stringify({ events }))
  const proc = Bun.spawn(["target/debug/stickers", "--script", script, "--snap", `target/${name}.png`, "--at", "1"], {
    env: { ...process.env, HOME: home }, stderr: "inherit",
  })
  assert.equal(await proc.exited, 0)
}
await run("paste", [
  { paste: "临时内容" },
  { type: "key", name: "a", cmd: true },
  { paste: note },
  { type: "tap", key: "pin" },
])
assert.equal(await Bun.file(`${data}/note.md`).text(), note)
assert.equal((await Bun.file(`${data}/window.json`).json()).pinned, false)
await run("restore", [
  { type: "key", name: "ArrowLeft" },
  { paste: "完成" },
  { type: "tap", key: "pin" },
])
assert.equal(await Bun.file(`${data}/note.md`).text(), note.slice(0,-1) + "完成\n")
assert.equal((await Bun.file(`${data}/window.json`).json()).pinned, true)
await run("long", [
  { type: "key", name: "a", cmd: true },
  { paste: "第一行\n" + "段落\n".repeat(60) + "最后一行" },
  { type: "key", name: "Enter" },
  { type: "type", text: "OK" },
])
assert.ok((await Bun.file(`${data}/note.md`).text()).endsWith("最后一行\nOK"))
