/** Mirrors the types in src-tauri/src. Keep both sides in step. */
import { invoke } from '@tauri-apps/api/core';
import type { Sample } from './stores/history';

export interface FanReading {
  temp_c: number | null;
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
  /** Why it runs slower than it could. Only under load. */
  slow: 'heat' | 'power' | null;
  apps: GpuApp[] | null;
}

/** A program that runs on the NVIDIA GPU and so keeps it awake. */
export interface GpuApp {
  name: string;
  /** Null when Windows has no choice for it. */
  path: string | null;
  /** It gets the Intel chip from its next start on. */
  intel: boolean;
}

/** What the battery held when full, once a day. */
export interface BatteryDay {
  /** Seconds since 1970. */
  time: number;
  full_mwh: number;
  design_mwh: number;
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

export type Effect = 'random' | 'spectrum' | 'wave' | 'heartbeat' | 'temperature' | 'battery' | 'mode' | 'screen' | 'music';
export interface OwnColour {
  name: string;
  zones: Zones;
}

/** The keyboard light as last set. The laptop cannot report it. */
export interface Light {
  colour: ColourName | null;
  zones: Zones | null;
  custom: Zones | null;
  /** Own colours with a name. */
  own: OwnColour[];
  brightness: number | null;
  breathing: boolean | null;
  /** Instead of a still light. Never together with breathing. */
  effect: Effect | null;
  sleep_s: number | null;
  restore: boolean;
  /** From the zone check. Empty until checked. */
  one_zone: boolean | null;
}

export interface ProfileResult {
  id: number;
  name: string;
  manual: boolean;
  running: boolean;
  interrupted: boolean;
  retry: boolean;
  before_brightness: number | null;
  before_hz: number | null;
  before_charge: ChargeChoice | null;
  rows: {
    part: 'Gpu' | 'Brightness' | 'Refresh' | 'Boost' | 'Charging' | 'Lighting' | 'Power' | 'Fans' | 'Mouse';
    status: 'Applied' | 'Verified' | 'Skipped' | 'Failed' | 'Unknown' | 'Restored';
    detail: string;
  }[];
}

export interface Live {
  profile_result: ProfileResult | null;
  firmware: { connected: boolean; last_read_ms: number | null; uncertain: boolean; readback_matches: boolean | null; generation: number; problem: string | null };
  sampled_at: number;
  fans: { cpu: FanReading; gpu: FanReading } | null;
  fans_error: string | null;
  /** `power_w` is for the whole chip, and empty where Windows does not measure it. */
  cpu: { load_pct: number; clock_mhz: number; power_w: number | null } | null;
  gpu: Gpu | null;
  memory: { used_mb: number; total_mb: number } | null;
  battery: Battery | null;
  /** Until it is empty, or until charging stops. */
  battery_min: number | null;
  charge_limit: ChargeLimit | null;
  capabilities: { nvidia_off: boolean; gpu_switch: boolean; breathing: boolean } | null;
  /** The NVIDIA GPU is being switched, or Windows is asking about it. */
  gpu_switching: boolean;
  gpu_pending: { id: number; reason: string } | null;
  old_app_running: boolean;
  old_app_notice: string | null;
  /** False on another laptop model: the app only watches it. */
  known_laptop: boolean;
  refresh_hz: number | null;
  /** Only while a profile has it. */
  screen_pct: number | null;
  /** The modes sent since the app started. */
  power_mode: PowerMode | null;
  fan_mode: FanMode | null;
  /** What a light that follows something shows now. */
  light_now: Zones | null;
  /** Both fans run at full speed for a while, and `fan_mode` comes back afterwards. Without `left_s` it lasts until the laptop is cool. */
  full: { left_s: number | null } | null;
  /** Quiet holds the processor at about 15 W. */
  cpu_held: boolean;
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
  light: Pick<Light, 'colour' | 'zones' | 'brightness' | 'breathing' | 'effect'>;
  refresh_hz: number | null;
  screen_pct: number | null;
  boost: Boost | null;
  charge: ChargeChoice | null;
  /** The name of a mouse profile. */
  mouse: string | null;
}
/** `on: false` charges to 100%. */
export interface ChargeChoice { on: boolean; start: number; stop: number }
/** What can be added to a profile, besides the mouse. */
export type Extra = 'screen' | 'boost' | 'charge';
/** Times are minutes since midnight. */
export type When =
  | { kind: 'charger' | 'battery' | 'screen' }
  | { kind: 'low'; pct: number }
  | { kind: 'program'; path: string }
  | { kind: 'time'; from: number; to: number }
  | { kind: 'hot'; temp_c: number; minutes: number };
/** The first one in the list that holds decides. */
export interface Rule { id: number; when: When; profile: string }
export interface Program { path: string; title: string }
/** In which power modes the processor may run above its base speed. */
export interface Boost {
  quiet: boolean;
  power_saving: boolean;
  entertainment: boolean;
  performance: boolean;
  /** Never on battery, whatever the mode says. */
  off_on_battery: boolean;
}
/** The small readings above other windows. At least one reading has to stay on. */
export interface Overlay {
  on: boolean;
  corner: 'top-left' | 'top-right' | 'bottom-left' | 'bottom-right';
  size: 'small' | 'medium' | 'large';
  temp: boolean;
  load: boolean;
  watts: boolean;
  fans: boolean;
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
  full_when_hot: boolean;
  /** The limit that comes back after charging to 100% once. */
  charge_once: { start: number; stop: number } | null;
  boost: Boost;
  overlay: Overlay;
  welcome_seen: boolean;
  curve: Curve | null;
  profiles: Profile[];
  mouse_profiles: MouseProfile[];
  shortcuts: Shortcut[];
  /** The icon next to the clock shows the temperature. */
  tray_temp: boolean;
  /** The question to GitHub about new versions. Off until chosen. */
  news: { on: boolean; asked: number | null };
  rules: Rule[];
  ruled: { winner: number | null } | null;
  charge: ChargeChoice | null;
}

/** `key` is a Windows virtual key code. */
export interface ShortcutKeys { ctrl: boolean; alt: boolean; shift: boolean; win: boolean; key: number }
export type ShortcutAction =
  | { kind: 'mode'; mode: PowerMode }
  | { kind: 'fan'; mode: FanMode }
  | { kind: 'next-mode' | 'full-speed' | 'light-up' | 'light-down' | 'light-switch' | 'window' | 'overlay' }
  | { kind: 'profile'; name: string }
  | { kind: 'open'; target: string }
  | { kind: 'type'; text: string };
/** One that opens or types something is off after an import. */
export interface Shortcut { keys: ShortcutKeys; action: ShortcutAction; on: boolean }
/** Why a shortcut is not taken. */
export type ShortcutRefusal = 'alone' | 'key' | 'windows' | 'programs' | 'listed' | 'taken' | 'many' | 'target' | 'missing' | 'text';

export type KeyLock = 'fn_lock' | 'win_lock' | 'swap';
export type Option = 'keep_in_tray' | 'restore_after_sleep' | 'notify_mode' | 'notify_locks' | 'warn_heat' | 'full_when_hot' | 'welcome_seen' | 'ask_version' | 'tray_temp';

export type Popup =
  | { kind: 'mode'; mode: PowerMode }
  | { kind: 'open_app' }
  | { kind: 'light'; level: number }
  | { kind: 'caps' | 'num' | 'scroll' | 'touchpad' | 'camera' | 'fn_lock' | 'airplane' | 'charging' | 'full_speed'; on: boolean }
  | { kind: 'fan'; mode: FanMode }
  | { kind: 'hot' | 'fans_full'; temp_c: number }
  | { kind: 'no_temps'; automatic: boolean }
  | { kind: 'settings'; restored: boolean }
  | { kind: 'restarted' | 'gpu_on' | 'back' }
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
/** The last day, or up to 7. */
export const getDays = (days: number) => invoke<Sample[]>('get_days', { days });
export const getLive = () => invoke<Live>('get_live');
export const getSystem = () => invoke<System>('get_system');
export const getConfig = () => invoke<Config>('get_config');
export const setTheme = (theme: NonNullable<Config['theme']>) => invoke<void>('set_theme', { theme });
/** Answers with a warning when the laptop mode changed but the Windows one did not. */
export const setPowerMode = (mode: PowerMode) => invoke<string | null>('set_power_mode', { mode });
export const cancelGpuSwitch = (id: number) => invoke<void>('cancel_gpu_switch', { id });
export const turnGpuOn = () => invoke<void>('turn_gpu_on');
export const setFanMode = (mode: FanMode) => invoke<void>('set_fan_mode', { mode });
/** Both fans at full speed for a minute, or back to the chosen mode. */
export const setFullSpeed = (on: boolean) => invoke<void>('set_full_speed', { on });
export const setBoost = (boost: Boost) => invoke<void>('set_boost', { boost });
/** The curve that is in the laptop now. */
export const getFanCurve = () => invoke<Curve>('get_fan_curve');
/** Also turns Custom on. */
export const setFanCurve = (curve: Curve) => invoke<void>('set_fan_curve', { curve });
export const saveProfile = (name: string) => invoke<void>('save_profile', { name });
export const updateProfile = (name: string) => invoke<void>('update_profile', { name });
export const renameProfile = (name: string, to: string) => invoke<void>('rename_profile', { name, to });
export const deleteProfile = (name: string) => invoke<void>('delete_profile', { name });
export const applyProfile = (name: string) => invoke<ProfileResult>('apply_profile', { name });
export const dismissProfileResult = (id: number) => invoke<void>('dismiss_profile_result', { id });
export const retryProfile = (id: number) => invoke<ProfileResult>('retry_profile', { id });
export const setRules = (rules: Rule[]) => invoke<void>('set_rules', { rules });
export const setProfilePart = (name: string, part: Extra, on: boolean) => invoke<void>('set_profile_part', { name, part, on });
export const setProfileMouse = (name: string, mouse: string | null) => invoke<void>('set_profile_mouse', { name, mouse });
export const getPrograms = () => invoke<Program[]>('get_programs');
export const pickProgram = () => invoke<string | null>('pick_program');
export const setRefreshRate = (hz: number) => invoke<void>('set_refresh_rate', { hz });
export const setMatchCharger = (on: boolean) => invoke<void>('set_match_charger', { on });
export const setColour = (name: ColourName, zones: Zones) => invoke<void>('set_colour', { name, zones });
export const setBrightness = (level: number) => invoke<void>('set_brightness', { level });
export const setBreathing = (on: boolean) => invoke<void>('set_breathing', { on });
export const setLightEffect = (effect: Effect | null) => invoke<void>('set_light_effect', { effect });
export const saveColour = (name: string, zones: Zones) => invoke<void>('save_colour', { name, zones });
export const deleteColour = (name: string) => invoke<void>('delete_colour', { name });
export const setLightSleep = (seconds: number) => invoke<void>('set_light_sleep', { seconds });
export const setLightRestore = (on: boolean) => invoke<void>('set_light_restore', { on });
export const setLightZones = (one: boolean) => invoke<void>('set_light_zones', { one });
/** `[start, stop]`, or null to charge to 100%. Answers with what the laptop then reports. */
export const setChargeOnce = (on: boolean) => invoke<void>('set_charge_once', { on });
export const getBatteryDays = () => invoke<BatteryDay[]>('get_battery_days');
export const setGpuChoice = (path: string, intel: boolean) => invoke<void>('set_gpu_choice', { path, intel });
export const setChargeLimit = (limit: [number, number] | null) => invoke<ChargeLimit>('set_charge_limit', { limit });
export const setKeyLock = (lock: KeyLock, on: boolean) => invoke<void>('set_key_lock', { lock, on });
export const setTouchpad = (on: boolean) => invoke<void>('set_touchpad', { on });
export const setCamera = (on: boolean) => invoke<void>('set_camera', { on });
export const setAirplane = (on: boolean) => invoke<void>('set_airplane', { on });
export const setOption = (option: Option, on: boolean) => invoke<void>('set_option', { option, on });
export const setOverlay = (look: Overlay) => invoke<void>('set_overlay', { look });
export const toggleOverlay = () => invoke<void>('toggle_overlay');
export const setAutostart = (on: boolean) => invoke<void>('set_autostart', { on });
export const setOldApp = (off: boolean) => invoke<void>('set_old_app', { off });
/** Answers with the file it wrote. */
export const exportSettings = () => invoke<string>('export_settings');
export const importSettings = (text: string) => invoke<void>('import_settings', { text });
/** Pages outside the app. The backend holds their addresses. */
export type Link = 'night_light' | 'display' | 'acer_support' | 'new_problem';
export const openLink = (link: Link) => invoke<void>('open_link', { link });
/** The newer version, if GitHub told about one. */
export const getNewVersion = () => invoke<string | null>('get_new_version');
export const openRelease = () => invoke<void>('open_release');
export const getReport = () => invoke<string>('get_report');
export const openLogs = () => invoke<void>('open_logs');
/** The ones that Windows or another program has now. */
export const getTakenShortcuts = () => invoke<ShortcutKeys[]>('get_taken_shortcuts');
/** While keys are recorded: otherwise the page does not get the ones in use. Ends by itself after 30 s. */
export const restShortcuts = (on: boolean) => invoke<void>('rest_shortcuts', { on });
export const checkShortcutKeys = (keys: ShortcutKeys) => invoke<ShortcutRefusal | null>('check_shortcut_keys', { keys });
export const addShortcut = (shortcut: Shortcut) => invoke<ShortcutRefusal | null>('add_shortcut', { shortcut });
export const removeShortcut = (keys: ShortcutKeys) => invoke<void>('remove_shortcut', { keys });
export const switchShortcut = (keys: ShortcutKeys, on: boolean) => invoke<void>('switch_shortcut', { keys, on });
export const getPopup = () => invoke<Popup | null>('get_popup');
export const showMain = () => invoke<void>('show_main');
