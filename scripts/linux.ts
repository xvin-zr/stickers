import { $ } from "bun"
import assert from "node:assert/strict"
import { mkdtempSync } from "node:fs"
import { tmpdir } from "node:os"

const home = mkdtempSync(`${tmpdir()}/stickers-`)
const state = Bun.file(`${home}/stickers/window.json`)
const position = [285, 225]
await Bun.write(state, JSON.stringify({ pinned: true, size: [360, 390], position }))

async function until(description: string, check: () => Promise<boolean>, timeout = 5000) {
  const deadline = performance.now() + timeout
  do {
    if (await check()) return
    await Bun.sleep(20)
  } while (performance.now() < deadline)
  assert.fail(description)
}

function launch() {
  return Bun.spawn(["stickers"], {
    env: { ...process.env, XDG_DATA_HOME: home },
    stderr: "inherit",
  })
}

async function open() {
  const app = launch()
  const id = (await $`timeout 20 xdotool search --sync --onlyvisible --pid ${app.pid}`.text()).trim()
  await until("Window frame did not return to the saved position", async () => {
    const info = await $`xwininfo -id ${id}`.text()
    return info.includes("-geometry 360x390+285+225")
  })
  return { app, id }
}

await until("Window manager did not start", async () =>
  (await $`xprop -root _NET_SUPPORTING_WM_CHECK`.text()).includes("window id #"))

const first = await open()
await $`xdotool windowactivate --sync ${first.id} key alt+F4`
assert.equal(await first.app.exited, 0)
const { app, id } = await open()
const above = async () => (await $`xprop -id ${id} _NET_WM_STATE`.text()).includes("_NET_WM_STATE_ABOVE")
await until("Missing initial pin", above)
await $`xdotool mousemove --window ${id} 338 22`
for (const expected of [false, true, false]) {
  await $`xdotool mousedown 1 mouseup 1`
  await until(`Pin did not switch to ${expected}`, async () =>
    await above() === expected && (await state.json()).pinned === expected, 500)
}

async function reopen() {
  const second = launch()
  await until("Second launch did not exit", async () => second.exitCode !== null)
  assert.equal(second.exitCode, 0)
  await until("Original window did not regain focus", async () =>
    (await $`xdotool getactivewindow`.nothrow().quiet().text()).trim() === id)
}

await $`xdotool windowminimize --sync ${id}`
await reopen()
const other = Bun.spawn(["xmessage", "-title", "Other", "Other window"])
await $`xdotool search --sync --onlyvisible --name "^Other$" windowactivate --sync`
await reopen()
other.kill()
assert.deepEqual((await state.json()).position, position)
app.kill()
