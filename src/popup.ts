import './lib/styles/fonts.css';
import './lib/styles/tokens.css';
import './lib/styles/base.css';
import { mount } from 'svelte';
import Popup from './popup/Popup.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('Missing #app element');
mount(Popup, { target });
