import { beforeEach, expect, test, vi } from 'vitest';

vi.stubGlobal('document', { documentElement: { toggleAttribute: () => false, dataset: {} } });
const { controls } = await import('./controls.svelte');

/** An action that ends when it is told to. */
function slow() {
  let end!: () => void;
  let fail!: (why: string) => void;
  const done = new Promise<void>((yes, no) => ((end = yes), (fail = no)));
  return { action: vi.fn(() => done), end, fail };
}

beforeEach(() => (controls.error = null));

test('a slow change holds up only its own group', async () => {
  const gpu = slow();
  const mode = controls.write('mode', gpu.action);
  const second = vi.fn(async () => undefined);
  await controls.write('mode', second);
  // A profile sets the mode too.
  await controls.write(['mode', 'fans'], second);
  expect(second).not.toHaveBeenCalled();
  await controls.write('light', second);
  await controls.write('fans', second);
  expect(second).toHaveBeenCalledTimes(2);
  expect([controls.isBusy('mode'), controls.isBusy('light')]).toEqual([true, false]);
  gpu.end();
  await mode;
  await controls.write('mode', second);
  expect(second).toHaveBeenCalledTimes(3);
});

test('no failure is lost when two changes run at once', async () => {
  const [gpu, camera] = [slow(), slow()];
  const both = [controls.write('mode', gpu.action), controls.write('camera', camera.action)];
  gpu.fail('no permission');
  await both[0];
  expect(controls.error).toBe('no permission');
  camera.fail('the camera did not change');
  await both[1];
  expect(controls.error).toBe('no permission. the camera did not change');
  await controls.write('light', async () => undefined);
  expect(controls.error).toBeNull();
});
