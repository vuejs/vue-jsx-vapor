import Vue from '@vitejs/plugin-vue'
import { defineConfig, lazyPlugins } from 'vite-plus'
import Inspect from 'vite-plugin-inspect'
import VueJsx from 'vue-jsx/vite'

const vdom = ['*/vdom/*.tsx']

export default defineConfig({
  // vite-plus runs oxc before plugins and oxc doesn't read `jsxImportSource`
  // from tsconfig, so point it at our runtime explicitly.
  oxc: {
    jsx: {
      importSource: 'vue-jsx',
    },
  },
  // The dep scanner transforms extracted `<script>` blocks on its own, using
  // `optimizeDeps.rolldownOptions.transform.jsx` (defaults to `react`) instead
  // of the root `oxc` config above.
  optimizeDeps: {
    rolldownOptions: {
      transform: {
        jsx: {
          importSource: 'vue-jsx',
        },
      },
    },
  },
  plugins: lazyPlugins(() => [
    Vue(),
    VueJsx({ include: vdom }),
    VueJsx({ exclude: vdom, vapor: true }),
    Inspect(),
  ]),
})
