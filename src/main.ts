import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
// Modified for OpenCluely-CN: install the runtime Chinese layer before mount.
import { installZh } from './lib/zh-localize';

// 界面汉化：在挂载前铺好观察器，后续渲染的文案会实时替换。
installZh();

const app = mount(App, {
  target: document.getElementById('app')!,
});

export default app;
