import { getSystem, type System } from '../ipc';

let loading: Promise<System> | undefined;
/** The parts do not change while the app runs, so they are read once. A failed read is tried again. */
export function system(): Promise<System> {
  loading ??= getSystem().catch((error: unknown) => {
    loading = undefined;
    throw error;
  });
  return loading;
}

export const memoryGb = (s: System) => s.memory.sticks.reduce((sum, stick) => sum + stick.size_gb, 0);
export const isNvidia = (g: System['graphics'][number]) => /nvidia/i.test(g.name);
