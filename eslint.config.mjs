import antfu from '@antfu/eslint-config'
// @ts-check
import withNuxt from './.nuxt/eslint.config.mjs'

export default withNuxt(
  antfu({
    vue: {
      a11y: true,
    },
    formatters: {
      /**
       * Format CSS, LESS, SCSS files, also the `<style>` blocks in Vue
       * By default uses Prettier
       */
      css: true,
      /**
       * Format HTML files
       * By default uses Prettier
       */
      html: true,
    },
    ignores: ['**/src-tauri', 'src/api/generated/**'],
    stylistic: true,
  }),
  {
    rules: {
      'no-console': 'off',
      'vue/block-order': [
        'error',
        {
          order: ['template', 'script', 'style'],
        },
      ],
      'pnpm/yaml-enforce-settings': 'off',
      // Reka UI controls (CheckboxRoot, SelectTrigger, ...) are linked to their <Label> via `for`/`id`
      'vue-a11y/label-has-for': [
        'error',
        {
          required: {
            some: ['nesting', 'id'],
          },
        },
      ],
    },
  },
)
