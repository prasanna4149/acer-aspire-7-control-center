import './lib/styles/fonts.css';
import './lib/styles/tokens.css';
import './lib/styles/base.css';
import { mount } from 'svelte';
import Flyout from './flyout/Flyout.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('Missing #app element');
mount(Flyout, { target });
