/** Mirrors the types in src-tauri/src. Keep both sides in step. */
import { invoke } from '@tauri-apps/api/core';
import type { Sample } from './stores/history';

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

export interface ChargeLimit {
  /** False means the battery charges to 100%. */
  on: boolean;
  start_pct: number;
  stop_pct: number;
  /** The values the laptop allows. */
  starts: number[];
  stops: number[];
}

export type ColourName = 'ember' | 'ocean' | 'violet' | 'rose' | 'amber' | 'mint' | 'white' | 'tricolour' | 'custom';
export type Rgb = [number, number, number];
/** Left, middle, right. */
export type Zones = [Rgb, Rgb, Rgb];

/** The keyboard light as last set. The laptop cannot report it. */
export interface Light {
  colour: ColourName | null;
  zones: Zones | null;
  custom: Zones | null;
  brightness: number | null;
  breathing: boolean | null;
  sleep_s: number | null;
  restore: boolean;
}

export interface Live {
  fans: { cpu: FanReading; gpu: FanReading } | null;
  fans_error: string | null;
  cpu: { load_pct: number; clock_mhz: number } | null;
  gpu: Gpu | null;
  memory: { used_mb: number; total_mb: number } | null;
  battery: Battery | null;
  charge_limit: ChargeLimit | null;
  capabilities: { nvidia_off: boolean; gpu_switch: boolean; breathing: boolean } | null;
  /** The NVIDIA GPU is being switched, or Windows is asking about it. */
  gpu_switching: boolean;
  old_app_running: boolean;
  /** False on another laptop model: the app only watches it. */
  known_laptop: boolean;
  refresh_hz: number | null;
  /** The modes sent since the app started. */
  power_mode: PowerMode | null;
  fan_mode: FanMode | null;
  key_locks: { fn_lock: boolean; win_lock: boolean; swap: boolean } | null;
  touchpad: boolean | null;
  camera: boolean | null;
  airplane: boolean | null;
  /** False when the Fn keys cannot be watched. */
  keys_ok: boolean;
  old_app_blocked: boolean;
  autostart: boolean;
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
/** The second and third point of each fan. The first and last are fixed. */
export interface Curve {
  cpu: [CurvePoint, CurvePoint];
  gpu: [CurvePoint, CurvePoint];
}
/** A part that is null is left alone. */
export interface Profile {
  name: string;
  power_mode: PowerMode | null;
  fan_mode: FanMode | null;
  curve: Curve | null;
  light: Pick<Light, 'colour' | 'zones' | 'brightness' | 'breathing'>;
  refresh_hz: number | null;
}
/** The names of the profiles; null does nothing. */
export interface Rules {
  charger: string | null;
  battery: string | null;
  low: string | null;
  low_pct: number;
}
export interface Config {
  theme: 'dark' | 'light' | 'windows' | null;
  match_charger: boolean;
  light: Light;
  keep_in_tray: boolean;
  restore_after_sleep: boolean;
  notify_mode: boolean;
  notify_locks: boolean;
  warn_heat: boolean;
  welcome_seen: boolean;
  curve: Curve | null;
  profiles: Profile[];
  mouse_profiles: MouseProfile[];
  rules: Rules;
}

export type KeyLock = 'fn_lock' | 'win_lock' | 'swap';
export type Option = 'keep_in_tray' | 'restore_after_sleep' | 'notify_mode' | 'notify_locks' | 'warn_heat' | 'welcome_seen';

export type Popup =
  | { kind: 'mode'; mode: PowerMode }
  | { kind: 'open_app' }
  | { kind: 'light'; level: number }
  | { kind: 'caps' | 'num' | 'scroll' | 'touchpad' | 'camera' | 'fn_lock' | 'airplane' | 'charging'; on: boolean }
  | { kind: 'fan'; mode: FanMode }
  | { kind: 'hot'; temp_c: number }
  | { kind: 'no_temps'; automatic: boolean }
  | { kind: 'settings'; restored: boolean }
  | { kind: 'restarted' | 'gpu_on' }
  | { kind: 'profile'; name: string }
  | { kind: 'failed'; text: string };

export interface MouseStage {
  on: boolean;
  dpi: number;
  colour: Rgb;
}
export interface MouseLight {
  /** 0 to 13: the order of `strings.mouseModes`. */
  mode: number;
  speed: number;
  brightness: number;
  direction: number;
  colours: { on: boolean; rgb: Rgb }[];
}
export type MouseFunction = 'off' | 'left' | 'middle' | 'right' | 'back' | 'forward' | 'dpi-loop' | 'desktop' | 'double-click' | 'fire' | 'dpi-up' | 'dpi-down' | 'light-loop';
export type MediaKey = 'volume-up' | 'volume-down' | 'mute' | 'play-pause' | 'next' | 'previous' | 'stop' | 'player' | 'browser' | 'mail' | 'calculator' | 'files';
export interface MacroStep {
  /** USB keyboard code, see `keys.ts`. */
  key: number;
  down: boolean;
  wait_ms: number;
}
export type MouseAction =
  | { kind: 'plain'; function: MouseFunction }
  | { kind: 'media'; key: MediaKey }
  | { kind: 'shortcut'; ctrl: boolean; shift: boolean; alt: boolean; win: boolean; key: number }
  | { kind: 'macro'; held: boolean; times: number; steps: MacroStep[] }
  | { kind: 'other'; code: number };
/** Everything that is kept in the mouse. */
export interface MouseSettings {
  stages: MouseStage[];
  /** The stage in use, from 0. */
  stage: number;
  polling_hz: number;
  fire_ms: number;
  light: MouseLight;
  buttons: MouseAction[];
}
export interface MouseStatus {
  settings: MouseSettings;
  undo: 'none' | 'ready' | 'unfinished';
  backup: boolean;
  /** The mouse maker's program is running. */
  other_program: boolean;
}
export interface MouseProfile {
  name: string;
  settings: MouseSettings;
}
/** Mouse and keyboard settings of Windows. */
export interface Input {
  speed: number;
  precision: boolean;
  scroll_lines: number;
  double_click_ms: number;
  swapped: boolean;
  repeat_delay: number;
  repeat_rate: number;
}

/** `other_program`: the mouse maker's program is running. */
export interface Plugged { mouse: boolean; keyboard: boolean; other_program: boolean }
export const getPlugged = () => invoke<Plugged>('get_plugged');
export const readMouse = () => invoke<MouseStatus>('read_mouse');
export const backUpMouse = () => invoke<void>('back_up_mouse');
/** `shown` is what was read before, so that a press on the DPI button in between is kept. */
export const saveMouse = (settings: MouseSettings, shown: MouseSettings) => invoke<MouseStatus>('save_mouse', { settings, shown });
export const undoMouse = () => invoke<MouseStatus>('undo_mouse');
export const restoreMouse = () => invoke<MouseStatus>('restore_mouse');
/** Shown on the mouse but not kept. Null goes back to the kept light. */
export const previewMouseLight = (light: MouseLight | null, stages: MouseStage[]) => invoke<void>('preview_mouse_light', { light, stages });
export const setMouseProfiles = (profiles: MouseProfile[]) => invoke<void>('set_mouse_profiles', { profiles });
export const getInput = () => invoke<Input>('get_input');
export const setInput = (input: Input) => invoke<Input>('set_input', { input });
export const getHistory = () => invoke<Sample[]>('get_history');
export const getLive = () => invoke<Live>('get_live');
export const getSystem = () => invoke<System>('get_system');
export const getConfig = () => invoke<Config>('get_config');
export const setTheme = (theme: NonNullable<Config['theme']>) => invoke<void>('set_theme', { theme });
/** Answers with a warning when the laptop mode changed but the Windows one did not. */
export const setPowerMode = (mode: PowerMode) => invoke<string | null>('set_power_mode', { mode });
export const turnGpuOn = () => invoke<void>('turn_gpu_on');
export const setFanMode = (mode: FanMode) => invoke<void>('set_fan_mode', { mode });
/** The curve that is in the laptop now. */
export const getFanCurve = () => invoke<Curve>('get_fan_curve');
/** Also turns Custom on. */
export const setFanCurve = (curve: Curve) => invoke<void>('set_fan_curve', { curve });
export const saveProfile = (name: string) => invoke<void>('save_profile', { name });
export const updateProfile = (name: string) => invoke<void>('update_profile', { name });
export const renameProfile = (name: string, to: string) => invoke<void>('rename_profile', { name, to });
export const deleteProfile = (name: string) => invoke<void>('delete_profile', { name });
export const applyProfile = (name: string) => invoke<void>('apply_profile', { name });
export const setRules = (rules: Rules) => invoke<void>('set_rules', { rules });
export const setRefreshRate = (hz: number) => invoke<void>('set_refresh_rate', { hz });
export const setMatchCharger = (on: boolean) => invoke<void>('set_match_charger', { on });
export const setColour = (name: ColourName, zones: Zones) => invoke<void>('set_colour', { name, zones });
export const setBrightness = (level: number) => invoke<void>('set_brightness', { level });
export const setBreathing = (on: boolean) => invoke<void>('set_breathing', { on });
export const setLightSleep = (seconds: number) => invoke<void>('set_light_sleep', { seconds });
export const setLightRestore = (on: boolean) => invoke<void>('set_light_restore', { on });
/** `[start, stop]`, or null to charge to 100%. Answers with what the laptop then reports. */
export const setChargeLimit = (limit: [number, number] | null) => invoke<ChargeLimit>('set_charge_limit', { limit });
export const setKeyLock = (lock: KeyLock, on: boolean) => invoke<void>('set_key_lock', { lock, on });
export const setTouchpad = (on: boolean) => invoke<void>('set_touchpad', { on });
export const setCamera = (on: boolean) => invoke<void>('set_camera', { on });
export const setAirplane = (on: boolean) => invoke<void>('set_airplane', { on });
export const setOption = (option: Option, on: boolean) => invoke<void>('set_option', { option, on });
export const setAutostart = (on: boolean) => invoke<void>('set_autostart', { on });
export const setOldApp = (off: boolean) => invoke<void>('set_old_app', { off });
/** Answers with the file it wrote. */
export const exportSettings = () => invoke<string>('export_settings');
export const importSettings = (text: string) => invoke<void>('import_settings', { text });
export const openLogs = () => invoke<void>('open_logs');
export const getPopup = () => invoke<Popup | null>('get_popup');
export const showMain = () => invoke<void>('show_main');
