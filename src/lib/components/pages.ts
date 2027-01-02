import BatteryMedium from '@lucide/svelte/icons/battery-medium';
import Cpu from '@lucide/svelte/icons/cpu';
import Fan from '@lucide/svelte/icons/fan';
import Gauge from '@lucide/svelte/icons/gauge';
import House from '@lucide/svelte/icons/house';
import Keyboard from '@lucide/svelte/icons/keyboard';
import MemoryStick from '@lucide/svelte/icons/memory-stick';
import Mouse from '@lucide/svelte/icons/mouse';
import Settings from '@lucide/svelte/icons/settings';
import type { Part } from '../stores/view.svelte';
import type { Page } from '../strings';

export const PAGES = [
  { id: 'home', Icon: House, words: 'laptop model temperature' },
  { id: 'modes', Icon: Gauge, words: 'power quiet saving entertainment performance refresh rate night light blue colour profile screen' },
  { id: 'cooling', Icon: Fan, words: 'fan rpm duty temperature heat' },
  { id: 'lighting', Icon: Keyboard, words: 'keyboard backlight colour' },
  { id: 'battery', Icon: BatteryMedium, words: 'charge limit health capacity' },
  { id: 'devices', Icon: Mouse, words: 'mouse keyboard ant esports gm320 mk1200 usb dpi polling macro buttons pointer speed double click key repeat scroll' },
  { id: 'system', Icon: Cpu, words: 'bios windows processor graphics memory ssd drive display' },
  { id: 'settings', Icon: Settings, words: 'theme dark light appearance shortcut hotkey keys tray new version update problem report logs help' },
] as const satisfies readonly { id: Page; Icon: unknown; words: string }[];

export const PART_INFO = {
  cpu: { Icon: Cpu, page: 'system', colour: '#ff864b', words: 'processor chip' },
  gpu: { Icon: Cpu, page: 'system', colour: '#65c3ff', words: 'graphics nvidia chip' },
  cooling: { Icon: Fan, page: 'cooling', colour: '#5bc5ff', words: 'fan heat pipe' },
  memory: { Icon: MemoryStick, page: 'system', colour: '#61d8bb', words: 'ram' },
  battery: { Icon: BatteryMedium, page: 'battery', colour: '#55dca7', words: 'charge' },
  lighting: { Icon: Keyboard, page: 'lighting', colour: '#ffa568', words: 'keyboard light' },
} as const satisfies Record<Part, { Icon: unknown; page: Page; colour: string; words: string }>;
