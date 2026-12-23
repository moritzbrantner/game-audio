// Runs against the real wasm build (scripts/build-web.sh writes web/pkg). Bun has no Web
// Audio: the backend is silent unless a test enables the fake AudioContext below, but the
// director always runs inside wasm memory.
import { expect, test } from "bun:test";
import { existsSync } from "node:fs";

import { createGameAudio } from "./index.js";

const built = existsSync(new URL("./pkg/game_audio_wasm_bg.wasm", import.meta.url));

const manifest = {
  clips: [{ id: "c", source: { tone: { frequency_hz: 440, duration_ms: 10 } } }],
  cues: [
    { kind: "hit", clips: ["c"], max_voices: 8 },
    { kind: "bed", clips: ["c"], bus: "ambience", loop: true, fade_ms: 800 },
  ],
};
const options = () => ({
  manifest,
  gestureTarget: new EventTarget(),
  document: Object.assign(new EventTarget(), { hidden: false }),
  onError: (error) => {
    throw error;
  },
});

class FakeParam {
  value = 1;
  cancelScheduledValues() {}
  setValueAtTime() {}
  linearRampToValueAtTime() {}
  setTargetAtTime(value) {
    this.target = value;
  }
}

class FakeNode {
  gain = new FakeParam();
  pan = new FakeParam();
  playbackRate = new FakeParam();
  onended = null;
  connect(node) {
    return node;
  }
  disconnect() {}
  start() {
    contexts.at(-1).started.push(this);
  }
  stop(when) {
    this.stoppedAt = when;
  }
}

let webAudio = false;
let contexts = [];
class FakeAudioContext {
  state = "suspended";
  currentTime = 0;
  sampleRate = 48000;
  destination = new FakeNode();
  started = [];
  constructor() {
    if (!webAudio) throw new Error("no Web Audio");
    contexts.push(this);
  }
  gains = [];
  createGain = () => {
    this.gains.push(new FakeNode());
    return this.gains.at(-1);
  };
  createStereoPanner = () => new FakeNode();
  createBufferSource = () => new FakeNode();
  createBuffer = () => ({ copyToChannel() {} });
  // Browsers report "running" only after the promise resolves.
  async resume() {
    await null;
    this.state = "running";
  }
  async suspend() {
    this.state = "suspended";
  }
  async close() {
    this.state = "closed";
  }
}
// The generated bindings capture the constructor once, when they load.
globalThis.AudioContext = FakeAudioContext;

test.skipIf(!built)("overlapping creates share one wasm instance (issue #4)", async () => {
  const [first, second] = await Promise.all([
    createGameAudio(options()),
    createGameAudio(options()),
  ]);
  expect(first.state()).toBe("unavailable");
  for (let i = 0; i < 50; i++) {
    expect(first.trigger({ key: `a${i}`, kind: "hit" }, i)).not.toBe("unavailable");
    expect(second.trigger({ key: `b${i}`, kind: "hit" }, i)).not.toBe("unavailable");
  }
  // Handles are independent: keys seen by one are new to the other.
  expect(second.trigger({ key: "a0", kind: "hit" }, 100)).toBe("started");
  expect(first.trigger({ key: "a0", kind: "hit" }, 100)).toBe("duplicate");

  // Disposing one (StrictMode's first mount) leaves the other working.
  first.dispose();
  expect(first.trigger({ key: "x", kind: "hit" })).toBe("unavailable");
  second.pump();
  expect(second.trigger({ key: "after-dispose", kind: "hit" }, 200)).toBe("started");
  second.applySettings({ master: 0.5 });
  second.dispose();

  const third = await createGameAudio(options());
  expect(third.trigger({ key: "third", kind: "hit" }, 0)).toBe("started");
  third.dispose();
});

const createWithWebAudio = async () => {
  contexts = [];
  const gestureTarget = new EventTarget();
  webAudio = true;
  const audio = await createGameAudio({
    ...options(),
    gestureTarget,
  });
  webAudio = false;
  return { audio, gestureTarget, context: contexts[0] };
};

test.skipIf(!built)("cues before the first gesture never play late in one burst", async () => {
  const { audio, gestureTarget, context } = await createWithWebAudio();
  for (let i = 0; i < 5; i++) audio.trigger({ key: `early${i}`, kind: "hit" }, i);
  audio.pump();
  expect(context.started).toHaveLength(0);
  expect(audio.activeVoices()).toBe(0);

  // The gesture's own cue still starts, although the context is not running yet.
  gestureTarget.dispatchEvent(new Event("pointerdown"));
  expect(audio.state()).toBe("suspended");
  audio.trigger({ key: "click", kind: "hit" }, 100);
  expect(context.started).toHaveLength(1);
  audio.dispose();
});

test.skipIf(!built)("a loop asked for before the first gesture starts with it and fades out on stopKey", async () => {
  const { audio, gestureTarget, context } = await createWithWebAudio();
  audio.trigger({ key: "bed:park", kind: "bed" }, 0);
  audio.trigger({ key: "bed:left", kind: "bed" }, 0);
  audio.pump();
  expect(context.started).toHaveLength(0);
  expect(audio.trigger({ key: "bed:park", kind: "bed" }, 1)).toBe("duplicate");
  audio.stopKey("bed:left");

  gestureTarget.dispatchEvent(new Event("pointerdown"));
  audio.pump();
  expect(context.started).toHaveLength(1);
  expect(context.started[0].loop).toBe(true);
  audio.reset();
  expect(audio.activeVoices()).toBe(1);

  audio.stopKey("bed:park");
  expect(context.started[0].stoppedAt).toBeCloseTo(0.8);
  expect(audio.activeVoices()).toBe(0);
  expect(audio.trigger({ key: "bed:park", kind: "bed" }, 2)).toBe("started");
  expect(context.started).toHaveLength(2);
  audio.dispose();
});

test.skipIf(!built)("ambience and music volumes set their own bus gains", async () => {
  const { audio, context } = await createWithWebAudio();
  audio.applySettings({ ambience: 0.5, music: 0 });
  expect(audio.applySetting("audio.music_volume", 100, true)).toBe(true);
  const targets = context.gains.map((node) => node.gain.target).filter((t) => t !== undefined);
  expect(targets).toEqual([0.25, 1]);
  audio.dispose();
});

test.skipIf(!built)("dispose closes the context and detaches ended callbacks", async () => {
  const { audio, gestureTarget, context } = await createWithWebAudio();
  gestureTarget.dispatchEvent(new Event("pointerdown"));
  audio.trigger({ key: "a", kind: "hit" }, 0);
  expect(context.started[0].onended).toBeFunction();
  audio.dispose();
  expect(context.state).toBe("closed");
  // A callback left on the source would call into freed wasm memory when the fade ends.
  expect(context.started[0].onended).toBeFalsy();
});
