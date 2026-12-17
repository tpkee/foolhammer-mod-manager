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
  {
    // Query keys sit at the bottom of their api file; they are only read inside functions
    files: ['src/api/**/*.ts'],
    rules: {
      'ts/no-use-before-define': [
        'error',
        {
          classes: false,
          functions: false,
          variables: false,
        },
      ],
    },
  },
  {
    // Only `api/` talks to the backend (docs/fe/structure.md)
    files: ['src/**/*.{ts,vue}'],
    ignores: [
      'src/api/**',
      'src/types/**',
      'src/utils/mappers/**',
      'src/plugins/query.ts',
    ],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            {
              group: ['~/api/generated/*', '**/api/generated/*'],
              message: 'Use the models of src/types and the queries and mutations of src/api instead.',
            },
            {
              group: ['@tauri-apps/api/core', '@tauri-apps/api/event'],
              message: 'Backend commands go through src/api; events through plugins/query.ts.',
            },
            {
              group: ['~/utils/mappers/*', '**/utils/mappers/*'],
              message: 'Mappers are used only by src/api; read the models from its queries.',
            },
          ],
        },
      ],
    },
  },
  {
    // Models and mappers import only types from the generated bindings (docs/fe/structure.md)
    files: ['src/types/**/*.ts', 'src/utils/mappers/**/*.ts'],
    rules: {
      'no-restricted-imports': 'off',
      'ts/no-restricted-imports': [
        'error',
        {
          patterns: [
            {
              group: ['~/api/generated/*', '**/api/generated/*'],
              allowTypeImports: true,
              message: 'Models and mappers import only types from the generated bindings.',
            },
          ],
        },
      ],
    },
  },
)
