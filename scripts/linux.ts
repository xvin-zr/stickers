import { $ } from "bun"
import { mkdtempSync } from "node:fs"
import assert from "node:assert/strict"

const home = mkdtempSync(`${process.env.RUNNER_TEMP ?? "/tmp"}/stickers-`)
const state = Bun.file(`${home}/stickers/window.json`)
const position = [285, 225]
await Bun.write(state, JSON.stringify({ pinned: true, size: [360,390], position }))
const launch = () => Bun.spawn(["stickers"], { env: {...process.env, XDG_DATA_HOME: home}, stderr: "inherit" })
async function open() {
  const p = launch()
  const id = (await $`timeout 20 xdotool search --sync --onlyvisible --pid ${p.pid}`.text()).trim()
  await Bun.sleep(500)
  console.log(await state.json())
  await $`xprop -id ${id} _NET_FRAME_EXTENTS _NET_WM_STATE`
  await $`xwininfo -id ${id}`
  await $`xdotool getwindowgeometry ${id}`
  return { p, id }
}
await Bun.sleep(1200)
const first = await open()
first.p.kill()
await first.p.exited
const {p,id} = await open()
await $`import -window root ${process.env.WM}-start.png`
await $`xdotool mousemove --window ${id} 338 22`
for (const expected of [false,true,false]) {
  const start = performance.now()
  await $`xdotool mousedown 1 mouseup 1`
  let pinned
  do {
    pinned = (await $`xprop -id ${id} _NET_WM_STATE`.text()).includes("_NET_WM_STATE_ABOVE")
    if (pinned === expected) break
    await Bun.sleep(15)
  } while (performance.now() - start < 2000)
  console.log({expected,pinned,elapsed:performance.now()-start,state:await state.json()})
  await Bun.sleep(100)
}
await $`xdotool type hello`
await Bun.sleep(300)
await $`import -window root ${process.env.WM}-end.png`
await $`xdotool windowminimize --sync ${id}`
const second = launch()
await Bun.sleep(1200)
console.log("second exit",second.exitCode)
const visible = (await $`xdotool search --onlyvisible --name Stickers`.nothrow().text()).trim()
console.log({visible,id})
if(second.exitCode === null) second.kill()
p.kill()
assert.equal(second.exitCode,0)
assert.equal(visible,id)
assert.deepEqual((await state.json()).position,position)
