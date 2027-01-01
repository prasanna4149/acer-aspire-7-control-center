/** Mirrors the types in src-tauri/src. Keep both sides in step. */
import { invoke } from '@tauri-apps/api/core';

export interface FanReading {
  temp_c: number;
  fan_rpm: number;
  duty_pct: number;
}

export interface GpuReadings {
  temp_c: number;
  load_pct: number;
  clock_mhz: number;
  power_w: number;
  memory_used_mb: number;
  memory_total_mb: number;
}

export type Gpu = { state: 'asleep' } | { state: 'off' } | { state: 'unknown' } | ({ state: 'awake' } & GpuReadings);

export interface Battery {
  level_pct: number;
  plugged_in: boolean;
  charging: boolean;
  stored_mwh: number | null;
  full_mwh: number | null;
  design_mwh: number | null;
  voltage_mv: number | null;
  rate_mw: number | null;
}

export interface Live {
  fans: { cpu: FanReading; gpu: FanReading } | null;
  fans_error: string | null;
  cpu: { load_pct: number; clock_mhz: number } | null;
  gpu: Gpu | null;
  memory: { used_mb: number; total_mb: number } | null;
  battery: Battery | null;
  charge_stop_pct: number | null;
  capabilities: { nvidia_off: boolean; gpu_switch: boolean } | null;
  old_app_running: boolean;
  refresh_hz: number | null;
  /** True when the fan readings are recorded, not read from the laptop. */
  sample: boolean;
}

export interface System {
  maker: string;
  model: string;
  bios: string;
  windows: string;
  cpu: { name: string; cores: number[]; threads: number };
  graphics: { name: string; driver: string }[];
  memory: {
    slots: number;
    max_gb: number;
    sticks: { size_gb: number; kind: string; speed_mts: number; maker: string; part: string }[];
  };
  drives: {
    name: string;
    size_gb: number;
    health: { temp_c: number; wear_pct: number; healthy: boolean } | null;
  }[];
  display: { width: number; height: number; refresh_hz: number; rates: number[] } | null;
}

export type PowerMode = 'quiet' | 'power-saving' | 'performance' | 'entertainment';
export type FanMode = 'automatic' | 'maximum' | 'custom';
export interface CurvePoint {
  temp_c: number;
  duty_pct: number;
}
export interface FanCurve {
  cpu: CurvePoint[];
  gpu: CurvePoint[];
}
export interface Config {
  theme: 'dark' | 'light' | 'windows' | null;
  match_charger: boolean;
}

export const getLive = () => invoke<Live>('get_live');
export const getSystem = () => invoke<System>('get_system');
export const getConfig = () => invoke<Config>('get_config');
export const setTheme = (theme: NonNullable<Config['theme']>) => invoke<void>('set_theme', { theme });
/** Answers with a warning when the laptop mode changed but the Windows one did not. */
export const setPowerMode = (mode: PowerMode) => invoke<string | null>('set_power_mode', { mode });
export const turnGpuOn = () => invoke<void>('turn_gpu_on');
export const setFanMode = (mode: FanMode) => invoke<void>('set_fan_mode', { mode });
export const getFanCurve = () => invoke<FanCurve>('get_fan_curve');
export const setRefreshRate = (hz: number) => invoke<void>('set_refresh_rate', { hz });
export const setMatchCharger = (on: boolean) => invoke<void>('set_match_charger', { on });
