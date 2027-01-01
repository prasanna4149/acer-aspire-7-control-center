import CirclePlay from '@lucide/svelte/icons/circle-play';
import Gauge from '@lucide/svelte/icons/gauge';
import Leaf from '@lucide/svelte/icons/leaf';
import Moon from '@lucide/svelte/icons/moon';
import type { PowerMode } from './ipc';

/** The four power modes, in the order shown. Texts say what the mode is for, not measured values. */
export const MODES = [
  { id: 'quiet', name: 'Quiet', Icon: Moon, colour: '#60c6ff', text: 'Lower fan noise for focused work.', speed: 'Low', noise: 'Lowest', nvidia: true },
  { id: 'power-saving', name: 'Power saving', Icon: Leaf, colour: '#52d99d', text: 'Turns off the NVIDIA GPU. Apps using it will close.', speed: 'Lowest', noise: 'Low', nvidia: false },
  { id: 'entertainment', name: 'Entertainment', Icon: CirclePlay, colour: '#b19bff', text: 'Balanced power for streaming and everyday work.', speed: 'Medium', noise: 'Medium', nvidia: true },
  { id: 'performance', name: 'Performance', Icon: Gauge, colour: '#ff773e', text: 'Full power for gaming and demanding tasks.', speed: 'Highest', noise: 'Highest', nvidia: true },
] as const satisfies readonly { id: PowerMode; [key: string]: unknown }[];
