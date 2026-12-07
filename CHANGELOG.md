# [3.3.0-rc.8](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.32...v3.3.0-rc.8) (2026-12-07)

### Bug Fixes

- **compiler-core:** keep svg, math and foreignObject as blocks in stable ([de4ae0d](https://github.com/vuejs/vue-jsx-vapor/commit/de4ae0d439ae0650c799fab23f38e5fbab0a4cbf))
- resolve jsx-dev-runtime in dev dependency scan ([dccb186](https://github.com/vuejs/vue-jsx-vapor/commit/dccb18619a8de8d296685d87f9b1ca0cdacf2a91))

### Features

- ship agent skills with the packages ([1de6ce9](https://github.com/vuejs/vue-jsx-vapor/commit/1de6ce9e0a809d47c57fe122dce71b9f87dad619))

# [3.3.0-rc.7](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.31...v3.3.0-rc.7) (2026-11-17)

# [3.3.0-rc.6](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.30...v3.3.0-rc.6) (2026-11-09)

### Bug Fixes

- **compiler:** bump [@emnapi](https://github.com/emnapi) to 2.0.0-beta.2 ([43c25dd](https://github.com/vuejs/vue-jsx-vapor/commit/43c25ddfad1afb4ffb3f3c7262f999c40e1f74db))

# [3.3.0-rc.5](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.29...v3.3.0-rc.5) (2026-10-25)

# [3.3.0-rc.4](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.28...v3.3.0-rc.4) (2026-10-18)

- feat(runtime)!: type event handlers with native DOM events ([4954a4c](https://github.com/vuejs/vue-jsx-vapor/commit/4954a4c96352094bd0492bdc47b10f5319a2433e)), closes [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82) [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82)

### Features

- **compiler:** return errors and warnings from transform ([81693b0](https://github.com/vuejs/vue-jsx-vapor/commit/81693b055ad909775838bb7d2a4d508f8f3aea2c))

### BREAKING CHANGES

- event payload types no longer extend React's synthetic
  events. `BaseSyntheticEvent`, `SyntheticEvent`, `AbstractView` and
  `ModifierKey` are removed.

# [3.3.0-rc.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.26...v3.3.0-rc.3) (2026-10-03)

- feat(runtime)!: default inheritAttrs to false and use attrs as props for defineComponent ([40fb25b](https://github.com/vuejs/vue-jsx-vapor/commit/40fb25b8a3687a45349a86a10eea6c40a99ca3f9))

### Bug Fixes

- **compiler-vapor:** preserve special boolean values with .attr ([2a5914f](https://github.com/vuejs/vue-jsx-vapor/commit/2a5914fd0cbc625642b7bcd1b1fbc922daeff051))
- **compiler/vapor:** update insert function to use context helper for consistency ([79415dc](https://github.com/vuejs/vue-jsx-vapor/commit/79415dcd6608761854b76682b5918d7c126226c9))
- **runtime:** drop the template placeholder when setNodes inserts before the anchor ([e9178f6](https://github.com/vuejs/vue-jsx-vapor/commit/e9178f6018acdab2d236ec654a20f267cfd1539b))

### BREAKING CHANGES

- components relying on automatic attribute fallthrough must
  spread attrs themselves. Import the two helpers from vue-jsx or
  @vue-jsx/runtime; Vue's own defineComponent and defineVaporComponent
  are unchanged.

# [3.3.0-rc.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.25...v3.3.0-rc.2) (2026-09-19)

### Bug Fixes

- **compiler-vapor:** keep raw values on v-model value props ([abb1a28](https://github.com/vuejs/vue-jsx-vapor/commit/abb1a286e31700bb734454e8d4e2d93d03786aa0))
- **compiler-vapor:** preserve raw checkbox values with .attr ([640833a](https://github.com/vuejs/vue-jsx-vapor/commit/640833a73a4b677a17ab8db3fe45eccf796fecec))
- **compiler-vapor:** stabilize dynamic slot function references ([edebf7c](https://github.com/vuejs/vue-jsx-vapor/commit/edebf7cc233926c52e68d9663579eaeba02d8eca))
- **compiler/vapor:** hydrate missing text among element children ([fb6762f](https://github.com/vuejs/vue-jsx-vapor/commit/fb6762fedd9c3725afe427e76773ba91be533d81))
- **compiler/vapor:** ignore key on <template> slots ([8603db5](https://github.com/vuejs/vue-jsx-vapor/commit/8603db5658de822e8421d8e1c526b4715ed5e0eb))
- **compiler/vapor:** keep number literals on slot outlet props ([7ab23be](https://github.com/vuejs/vue-jsx-vapor/commit/7ab23be69e6b5bcfd2a05ee2b5afeab5eab99f82))
- **compiler/vapor:** keep the leading newline of pre and textarea ([8e0ac6a](https://github.com/vuejs/vue-jsx-vapor/commit/8e0ac6aa5eb60ae04c9306f6df5cb41a4c8eb50d))
- **compiler/vapor:** pass custom directive arguments as getters ([0c9e435](https://github.com/vuejs/vue-jsx-vapor/commit/0c9e435f96cee766a121217352026784d55dc3ff))
- **compiler/vapor:** preserve fragment ownership when hydrating empty ([1bf5416](https://github.com/vuejs/vue-jsx-vapor/commit/1bf5416429a6f2ba13f70fe104bbe636967b3677))
- **compiler/vapor:** process v-for callback parameter defaults ([85c1283](https://github.com/vuejs/vue-jsx-vapor/commit/85c128364316b477a54e3cecbfb94648921f22f2))
- **compiler/vapor:** resolve v-for aliases through their ast ([56b0109](https://github.com/vuejs/vue-jsx-vapor/commit/56b0109e6810ea4dc76de33dafe6d9f68f0ec8ff))
- **compiler/vapor:** set element text for textContent bindings ([92f6698](https://github.com/vuejs/vue-jsx-vapor/commit/92f66980efcb72f698b86cd5e04eba2b82e46ab0))
- **types:** correct infer slots for vue generate component ([23c626b](https://github.com/vuejs/vue-jsx-vapor/commit/23c626b851d2487d72e0ca957f2accc6a638bd71)), closes [#72](https://github.com/vuejs/vue-jsx-vapor/issues/72)

# [3.3.0-rc.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.24...v3.3.0-rc.1) (2026-09-13)

### Bug Fixes

- **compiler-vapor:** emit createElement-backed children nested in a ([e25739e](https://github.com/vuejs/vue-jsx-vapor/commit/e25739e7e34ef452c9f2f09c250b23752918ad01))
- **compiler/vapor:** create dynamic component element fallbacks in the ([46db99c](https://github.com/vuejs/vue-jsx-vapor/commit/46db99c8af5587d4893a4384c134f99e19571012))
- **compiler/vdom:** remove root Fragment text optimization ([b50d8a4](https://github.com/vuejs/vue-jsx-vapor/commit/b50d8a46a77ca6f06953b8ca63ea854786102dc9))
- **compiler:** declare package as ESM ([24cf4c8](https://github.com/vuejs/vue-jsx-vapor/commit/24cf4c8a4640016f77529f33b377807645c118bd))
- **types:** use any instead of Props for functional component ([06eaedd](https://github.com/vuejs/vue-jsx-vapor/commit/06eaedd5dc330acbdf815bdecf657ca96adc42dc)), closes [#70](https://github.com/vuejs/vue-jsx-vapor/issues/70)
- **types/eslint:** use FlatConfig instead of ClassicConfig ([48bed78](https://github.com/vuejs/vue-jsx-vapor/commit/48bed78a6a0127bfc3ecca696d260b06e288d966))
- **types:** correct native element ref and slot types ([3e61d81](https://github.com/vuejs/vue-jsx-vapor/commit/3e61d81d7d3ee181ff47585abd2ec8b41a337247))
- **types:** infer Vapor block type via conditional type ([40c6e8f](https://github.com/vuejs/vue-jsx-vapor/commit/40c6e8f30569df510d956b2c32ced699df83df96))
- **types:** preserve union component props ([2571d88](https://github.com/vuejs/vue-jsx-vapor/commit/2571d88f6cb7b9410d41d17895a5c62252a31024))
- **types:** use NodeChild instead of RenderResult for defineComponent ([819a48c](https://github.com/vuejs/vue-jsx-vapor/commit/819a48c95552f51a36f09b5530ab1f6bf8689075))
- **vapor:** correct v-once handling for components, slots and directives ([4d640b1](https://github.com/vuejs/vue-jsx-vapor/commit/4d640b11aa4b6e04d53b70bde2355b7f9537aa74))

# [3.3.0-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.3.0-beta.1) (2026-08-25)

### Features

- add vue-jsx package ([2b0cc1f](https://github.com/vuejs/vue-jsx-vapor/commit/2b0cc1ff18d2efb4e59a423d44e6abf677787d10))
- expose vue-jsx/vapor ([89322ee](https://github.com/vuejs/vue-jsx-vapor/commit/89322ee4ad91f03b24b0893e9032bf35cdf78ef0))

# [3.3.0-rc.7](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.31...v3.3.0-rc.7) (2026-11-17)

## [3.2.32](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.30...v3.2.32) (2026-12-04)

### Bug Fixes

- **compiler-vapor:** keep static camelCase dom props out of the template ([84109d7](https://github.com/vuejs/vue-jsx-vapor/commit/84109d7aafe577d4d80d4d29d9e361224416f2e1))
- **compiler/vapor:** avoid inlining foster-parented literal text ([71037e0](https://github.com/vuejs/vue-jsx-vapor/commit/71037e02a0130256820a4e26979534168daa11a4))
- **compiler/vapor:** bind the style of a v-show element at runtime ([eecb3cf](https://github.com/vuejs/vue-jsx-vapor/commit/eecb3cf67ca4bc44c73d12a84483e362e755ce98))
- **compiler/vapor:** freeze spread props under v-once ([826ce8b](https://github.com/vuejs/vue-jsx-vapor/commit/826ce8b3d5b8483f98a297c7e1e063298c0d1935))
- **compiler/vapor:** hydrate <slot v-if> in <template v-for> ([71eeab4](https://github.com/vuejs/vue-jsx-vapor/commit/71eeab49816c69df8c8139f2a1bcbc2d8d154702))
- **compiler/vapor:** ignore v-text children without an expression ([d34cfdf](https://github.com/vuejs/vue-jsx-vapor/commit/d34cfdfec08049f7105707592fc3ffeaae4eaab8))
- **compiler/vapor:** resolve namespaced component tags ([9da1223](https://github.com/vuejs/vue-jsx-vapor/commit/9da122355895e7958f0bc8660ff586fea9529626))
- **macros:** resolve string, numeric and computed keys in destructured props ([#87](https://github.com/vuejs/vue-jsx-vapor/issues/87)) ([6d2b665](https://github.com/vuejs/vue-jsx-vapor/commit/6d2b6659b1e41068a01729847e1ecbe8825a9a3a)), closes [#86](https://github.com/vuejs/vue-jsx-vapor/issues/86)

### Features

- **compiler-vdom:** port stringifyStatic from compiler-dom ([227516a](https://github.com/vuejs/vue-jsx-vapor/commit/227516afad7f07c0e98542b989568d46d7cc6aac))
- **compiler:** support camelCase event modifiers on native DOM events ([#80](https://github.com/vuejs/vue-jsx-vapor/issues/80)) ([25f3b06](https://github.com/vuejs/vue-jsx-vapor/commit/25f3b06c2bc9f78ba15dce87bcffbaad6219fd00))

## [3.2.31](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.30...v3.2.31) (2026-11-16)

### Bug Fixes

- **compiler-vapor:** keep static camelCase dom props out of the template ([84109d7](https://github.com/vuejs/vue-jsx-vapor/commit/84109d7aafe577d4d80d4d29d9e361224416f2e1))
- **macros:** resolve string, numeric and computed keys in destructured props ([#87](https://github.com/vuejs/vue-jsx-vapor/issues/87)) ([6d2b665](https://github.com/vuejs/vue-jsx-vapor/commit/6d2b6659b1e41068a01729847e1ecbe8825a9a3a)), closes [#86](https://github.com/vuejs/vue-jsx-vapor/issues/86)

# [3.3.0-rc.6](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.30...v3.3.0-rc.6) (2026-11-09)

### Bug Fixes

- **compiler:** bump [@emnapi](https://github.com/emnapi) to 2.0.0-beta.2 ([43c25dd](https://github.com/vuejs/vue-jsx-vapor/commit/43c25ddfad1afb4ffb3f3c7262f999c40e1f74db))

# [3.3.0-rc.5](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.29...v3.3.0-rc.5) (2026-10-25)

# [3.3.0-rc.4](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.28...v3.3.0-rc.4) (2026-10-18)

- feat(runtime)!: type event handlers with native DOM events ([4954a4c](https://github.com/vuejs/vue-jsx-vapor/commit/4954a4c96352094bd0492bdc47b10f5319a2433e)), closes [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82) [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82)

### Features

- **compiler:** return errors and warnings from transform ([81693b0](https://github.com/vuejs/vue-jsx-vapor/commit/81693b055ad909775838bb7d2a4d508f8f3aea2c))

### BREAKING CHANGES

- event payload types no longer extend React's synthetic
  events. `BaseSyntheticEvent`, `SyntheticEvent`, `AbstractView` and
  `ModifierKey` are removed.

# [3.3.0-rc.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.26...v3.3.0-rc.3) (2026-10-03)

- feat(runtime)!: default inheritAttrs to false and use attrs as props for defineComponent ([40fb25b](https://github.com/vuejs/vue-jsx-vapor/commit/40fb25b8a3687a45349a86a10eea6c40a99ca3f9))

### Bug Fixes

- **compiler-vapor:** preserve special boolean values with .attr ([2a5914f](https://github.com/vuejs/vue-jsx-vapor/commit/2a5914fd0cbc625642b7bcd1b1fbc922daeff051))
- **compiler/vapor:** update insert function to use context helper for consistency ([79415dc](https://github.com/vuejs/vue-jsx-vapor/commit/79415dcd6608761854b76682b5918d7c126226c9))
- **runtime:** drop the template placeholder when setNodes inserts before the anchor ([e9178f6](https://github.com/vuejs/vue-jsx-vapor/commit/e9178f6018acdab2d236ec654a20f267cfd1539b))

### BREAKING CHANGES

- components relying on automatic attribute fallthrough must
  spread attrs themselves. Import the two helpers from vue-jsx or
  @vue-jsx/runtime; Vue's own defineComponent and defineVaporComponent
  are unchanged.

# [3.3.0-rc.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.25...v3.3.0-rc.2) (2026-09-19)

### Bug Fixes

- **compiler-vapor:** keep raw values on v-model value props ([abb1a28](https://github.com/vuejs/vue-jsx-vapor/commit/abb1a286e31700bb734454e8d4e2d93d03786aa0))
- **compiler-vapor:** preserve raw checkbox values with .attr ([640833a](https://github.com/vuejs/vue-jsx-vapor/commit/640833a73a4b677a17ab8db3fe45eccf796fecec))
- **compiler-vapor:** stabilize dynamic slot function references ([edebf7c](https://github.com/vuejs/vue-jsx-vapor/commit/edebf7cc233926c52e68d9663579eaeba02d8eca))
- **compiler/vapor:** hydrate missing text among element children ([fb6762f](https://github.com/vuejs/vue-jsx-vapor/commit/fb6762fedd9c3725afe427e76773ba91be533d81))
- **compiler/vapor:** ignore key on <template> slots ([8603db5](https://github.com/vuejs/vue-jsx-vapor/commit/8603db5658de822e8421d8e1c526b4715ed5e0eb))
- **compiler/vapor:** keep number literals on slot outlet props ([7ab23be](https://github.com/vuejs/vue-jsx-vapor/commit/7ab23be69e6b5bcfd2a05ee2b5afeab5eab99f82))
- **compiler/vapor:** keep the leading newline of pre and textarea ([8e0ac6a](https://github.com/vuejs/vue-jsx-vapor/commit/8e0ac6aa5eb60ae04c9306f6df5cb41a4c8eb50d))
- **compiler/vapor:** pass custom directive arguments as getters ([0c9e435](https://github.com/vuejs/vue-jsx-vapor/commit/0c9e435f96cee766a121217352026784d55dc3ff))
- **compiler/vapor:** preserve fragment ownership when hydrating empty ([1bf5416](https://github.com/vuejs/vue-jsx-vapor/commit/1bf5416429a6f2ba13f70fe104bbe636967b3677))
- **compiler/vapor:** process v-for callback parameter defaults ([85c1283](https://github.com/vuejs/vue-jsx-vapor/commit/85c128364316b477a54e3cecbfb94648921f22f2))
- **compiler/vapor:** resolve v-for aliases through their ast ([56b0109](https://github.com/vuejs/vue-jsx-vapor/commit/56b0109e6810ea4dc76de33dafe6d9f68f0ec8ff))
- **compiler/vapor:** set element text for textContent bindings ([92f6698](https://github.com/vuejs/vue-jsx-vapor/commit/92f66980efcb72f698b86cd5e04eba2b82e46ab0))
- **types:** correct infer slots for vue generate component ([23c626b](https://github.com/vuejs/vue-jsx-vapor/commit/23c626b851d2487d72e0ca957f2accc6a638bd71)), closes [#72](https://github.com/vuejs/vue-jsx-vapor/issues/72)

# [3.3.0-rc.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.24...v3.3.0-rc.1) (2026-09-13)

### Bug Fixes

- **compiler-vapor:** emit createElement-backed children nested in a ([e25739e](https://github.com/vuejs/vue-jsx-vapor/commit/e25739e7e34ef452c9f2f09c250b23752918ad01))
- **compiler/vapor:** create dynamic component element fallbacks in the ([46db99c](https://github.com/vuejs/vue-jsx-vapor/commit/46db99c8af5587d4893a4384c134f99e19571012))
- **compiler/vdom:** remove root Fragment text optimization ([b50d8a4](https://github.com/vuejs/vue-jsx-vapor/commit/b50d8a46a77ca6f06953b8ca63ea854786102dc9))
- **compiler:** declare package as ESM ([24cf4c8](https://github.com/vuejs/vue-jsx-vapor/commit/24cf4c8a4640016f77529f33b377807645c118bd))
- **types:** use any instead of Props for functional component ([06eaedd](https://github.com/vuejs/vue-jsx-vapor/commit/06eaedd5dc330acbdf815bdecf657ca96adc42dc)), closes [#70](https://github.com/vuejs/vue-jsx-vapor/issues/70)
- **types/eslint:** use FlatConfig instead of ClassicConfig ([48bed78](https://github.com/vuejs/vue-jsx-vapor/commit/48bed78a6a0127bfc3ecca696d260b06e288d966))
- **types:** correct native element ref and slot types ([3e61d81](https://github.com/vuejs/vue-jsx-vapor/commit/3e61d81d7d3ee181ff47585abd2ec8b41a337247))
- **types:** infer Vapor block type via conditional type ([40c6e8f](https://github.com/vuejs/vue-jsx-vapor/commit/40c6e8f30569df510d956b2c32ced699df83df96))
- **types:** preserve union component props ([2571d88](https://github.com/vuejs/vue-jsx-vapor/commit/2571d88f6cb7b9410d41d17895a5c62252a31024))
- **types:** use NodeChild instead of RenderResult for defineComponent ([819a48c](https://github.com/vuejs/vue-jsx-vapor/commit/819a48c95552f51a36f09b5530ab1f6bf8689075))
- **vapor:** correct v-once handling for components, slots and directives ([4d640b1](https://github.com/vuejs/vue-jsx-vapor/commit/4d640b11aa4b6e04d53b70bde2355b7f9537aa74))

# [3.3.0-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.3.0-beta.1) (2026-08-25)

### Features

- add vue-jsx package ([2b0cc1f](https://github.com/vuejs/vue-jsx-vapor/commit/2b0cc1ff18d2efb4e59a423d44e6abf677787d10))
- expose vue-jsx/vapor ([89322ee](https://github.com/vuejs/vue-jsx-vapor/commit/89322ee4ad91f03b24b0893e9032bf35cdf78ef0))

# [3.3.0-rc.6](https://github.com/vuejs/vue-jsx-vapor/compare/v3.3.0-rc.5...v3.3.0-rc.6) (2026-11-09)

### Bug Fixes

- **compiler/vapor:** hydrate a v-if chain by the branch the server ([c15e801](https://github.com/vuejs/vue-jsx-vapor/commit/c15e801ec97a5aeaec3e3f14c8f1c03ed6e514f9))
- **compiler/vapor:** normalize slot props at compile time ([4787d2c](https://github.com/vuejs/vue-jsx-vapor/commit/4787d2c573e0372c8e7b203e4d16b3ad691f90aa))
- **compiler/vapor:** pass the key of <slot> as a slot prop like vdom ([906752b](https://github.com/vuejs/vue-jsx-vapor/commit/906752bf533cb4329c93b66497edae6b22b26bbb))
- **compiler/vapor:** resolve slot props inside an element expression ([098093a](https://github.com/vuejs/vue-jsx-vapor/commit/098093af308de9f31f5a13cca48ec1339ecef1ed))
- **compiler:** bump [@emnapi](https://github.com/emnapi) to 2.0.0-beta.2 ([43c25dd](https://github.com/vuejs/vue-jsx-vapor/commit/43c25ddfad1afb4ffb3f3c7262f999c40e1f74db))

### Performance Improvements

- **compiler-vapor:** index returned roots per block ([b417a30](https://github.com/vuejs/vue-jsx-vapor/commit/b417a30335773352fe8603cc6fbf136a3cd35e1a))
- **compiler/vapor:** cache the v-if chain head and tail while ([3b6f2cc](https://github.com/vuejs/vue-jsx-vapor/commit/3b6f2cc8b3a6c17b37c269f265246c245e87b81b))

# [3.3.0-rc.5](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.29...v3.3.0-rc.5) (2026-10-25)

# [3.3.0-rc.4](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.28...v3.3.0-rc.4) (2026-10-18)

- feat(runtime)!: type event handlers with native DOM events ([4954a4c](https://github.com/vuejs/vue-jsx-vapor/commit/4954a4c96352094bd0492bdc47b10f5319a2433e)), closes [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82) [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82)

### Features

- **compiler:** return errors and warnings from transform ([81693b0](https://github.com/vuejs/vue-jsx-vapor/commit/81693b055ad909775838bb7d2a4d508f8f3aea2c))

### BREAKING CHANGES

- event payload types no longer extend React's synthetic
  events. `BaseSyntheticEvent`, `SyntheticEvent`, `AbstractView` and
  `ModifierKey` are removed.

# [3.3.0-rc.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.26...v3.3.0-rc.3) (2026-10-03)

- feat(runtime)!: default inheritAttrs to false and use attrs as props for defineComponent ([40fb25b](https://github.com/vuejs/vue-jsx-vapor/commit/40fb25b8a3687a45349a86a10eea6c40a99ca3f9))

### Bug Fixes

- **compiler-vapor:** preserve special boolean values with .attr ([2a5914f](https://github.com/vuejs/vue-jsx-vapor/commit/2a5914fd0cbc625642b7bcd1b1fbc922daeff051))
- **compiler/vapor:** update insert function to use context helper for consistency ([79415dc](https://github.com/vuejs/vue-jsx-vapor/commit/79415dcd6608761854b76682b5918d7c126226c9))
- **runtime:** drop the template placeholder when setNodes inserts before the anchor ([e9178f6](https://github.com/vuejs/vue-jsx-vapor/commit/e9178f6018acdab2d236ec654a20f267cfd1539b))

### BREAKING CHANGES

- components relying on automatic attribute fallthrough must
  spread attrs themselves. Import the two helpers from vue-jsx or
  @vue-jsx/runtime; Vue's own defineComponent and defineVaporComponent
  are unchanged.

# [3.3.0-rc.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.25...v3.3.0-rc.2) (2026-09-19)

### Bug Fixes

- **compiler-vapor:** keep raw values on v-model value props ([abb1a28](https://github.com/vuejs/vue-jsx-vapor/commit/abb1a286e31700bb734454e8d4e2d93d03786aa0))
- **compiler-vapor:** preserve raw checkbox values with .attr ([640833a](https://github.com/vuejs/vue-jsx-vapor/commit/640833a73a4b677a17ab8db3fe45eccf796fecec))
- **compiler-vapor:** stabilize dynamic slot function references ([edebf7c](https://github.com/vuejs/vue-jsx-vapor/commit/edebf7cc233926c52e68d9663579eaeba02d8eca))
- **compiler/vapor:** hydrate missing text among element children ([fb6762f](https://github.com/vuejs/vue-jsx-vapor/commit/fb6762fedd9c3725afe427e76773ba91be533d81))
- **compiler/vapor:** ignore key on <template> slots ([8603db5](https://github.com/vuejs/vue-jsx-vapor/commit/8603db5658de822e8421d8e1c526b4715ed5e0eb))
- **compiler/vapor:** keep number literals on slot outlet props ([7ab23be](https://github.com/vuejs/vue-jsx-vapor/commit/7ab23be69e6b5bcfd2a05ee2b5afeab5eab99f82))
- **compiler/vapor:** keep the leading newline of pre and textarea ([8e0ac6a](https://github.com/vuejs/vue-jsx-vapor/commit/8e0ac6aa5eb60ae04c9306f6df5cb41a4c8eb50d))
- **compiler/vapor:** pass custom directive arguments as getters ([0c9e435](https://github.com/vuejs/vue-jsx-vapor/commit/0c9e435f96cee766a121217352026784d55dc3ff))
- **compiler/vapor:** preserve fragment ownership when hydrating empty ([1bf5416](https://github.com/vuejs/vue-jsx-vapor/commit/1bf5416429a6f2ba13f70fe104bbe636967b3677))
- **compiler/vapor:** process v-for callback parameter defaults ([85c1283](https://github.com/vuejs/vue-jsx-vapor/commit/85c128364316b477a54e3cecbfb94648921f22f2))
- **compiler/vapor:** resolve v-for aliases through their ast ([56b0109](https://github.com/vuejs/vue-jsx-vapor/commit/56b0109e6810ea4dc76de33dafe6d9f68f0ec8ff))
- **compiler/vapor:** set element text for textContent bindings ([92f6698](https://github.com/vuejs/vue-jsx-vapor/commit/92f66980efcb72f698b86cd5e04eba2b82e46ab0))
- **types:** correct infer slots for vue generate component ([23c626b](https://github.com/vuejs/vue-jsx-vapor/commit/23c626b851d2487d72e0ca957f2accc6a638bd71)), closes [#72](https://github.com/vuejs/vue-jsx-vapor/issues/72)

# [3.3.0-rc.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.24...v3.3.0-rc.1) (2026-09-13)

### Bug Fixes

- **compiler-vapor:** emit createElement-backed children nested in a ([e25739e](https://github.com/vuejs/vue-jsx-vapor/commit/e25739e7e34ef452c9f2f09c250b23752918ad01))
- **compiler/vapor:** create dynamic component element fallbacks in the ([46db99c](https://github.com/vuejs/vue-jsx-vapor/commit/46db99c8af5587d4893a4384c134f99e19571012))
- **compiler/vdom:** remove root Fragment text optimization ([b50d8a4](https://github.com/vuejs/vue-jsx-vapor/commit/b50d8a46a77ca6f06953b8ca63ea854786102dc9))
- **compiler:** declare package as ESM ([24cf4c8](https://github.com/vuejs/vue-jsx-vapor/commit/24cf4c8a4640016f77529f33b377807645c118bd))
- **types:** use any instead of Props for functional component ([06eaedd](https://github.com/vuejs/vue-jsx-vapor/commit/06eaedd5dc330acbdf815bdecf657ca96adc42dc)), closes [#70](https://github.com/vuejs/vue-jsx-vapor/issues/70)
- **types/eslint:** use FlatConfig instead of ClassicConfig ([48bed78](https://github.com/vuejs/vue-jsx-vapor/commit/48bed78a6a0127bfc3ecca696d260b06e288d966))
- **types:** correct native element ref and slot types ([3e61d81](https://github.com/vuejs/vue-jsx-vapor/commit/3e61d81d7d3ee181ff47585abd2ec8b41a337247))
- **types:** infer Vapor block type via conditional type ([40c6e8f](https://github.com/vuejs/vue-jsx-vapor/commit/40c6e8f30569df510d956b2c32ced699df83df96))
- **types:** preserve union component props ([2571d88](https://github.com/vuejs/vue-jsx-vapor/commit/2571d88f6cb7b9410d41d17895a5c62252a31024))
- **types:** use NodeChild instead of RenderResult for defineComponent ([819a48c](https://github.com/vuejs/vue-jsx-vapor/commit/819a48c95552f51a36f09b5530ab1f6bf8689075))
- **vapor:** correct v-once handling for components, slots and directives ([4d640b1](https://github.com/vuejs/vue-jsx-vapor/commit/4d640b11aa4b6e04d53b70bde2355b7f9537aa74))

# [3.3.0-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.3.0-beta.1) (2026-08-25)

### Features

- add vue-jsx package ([2b0cc1f](https://github.com/vuejs/vue-jsx-vapor/commit/2b0cc1ff18d2efb4e59a423d44e6abf677787d10))
- expose vue-jsx/vapor ([89322ee](https://github.com/vuejs/vue-jsx-vapor/commit/89322ee4ad91f03b24b0893e9032bf35cdf78ef0))

## [3.2.29](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.28...v3.2.29) (2026-10-25)

### Bug Fixes

- **compiler-vapor:** align v-once on v-else-if chains with vdom ([2fd801d](https://github.com/vuejs/vue-jsx-vapor/commit/2fd801d7c06a8c4b9ec2a06b211152a2318a2ad7))
- **compiler-vapor:** compile long v-else-if chains to a flat ([b8d650d](https://github.com/vuejs/vue-jsx-vapor/commit/b8d650dd82156dc9827b93c8a0cd9b63075e2939))
- **compiler-vapor:** create breakout elements in foreign content and ([9564176](https://github.com/vuejs/vue-jsx-vapor/commit/956417638c8ff9c6011dd4598b734c2001867c44))
- **compiler-vapor:** fall through cloneVNode extras to the vapor slot ([d7978d8](https://github.com/vuejs/vue-jsx-vapor/commit/d7978d85c0d37a58a4b66cbbff4ed7cbc06199f5))
- **compiler-vapor:** give a template of its own to a descendant the ([abe3c7a](https://github.com/vuejs/vue-jsx-vapor/commit/abe3c7a05badd94c001c525ba86e840f686fe34b))
- **compiler-vapor:** keep the end tag of a special element under a ([498d147](https://github.com/vuejs/vue-jsx-vapor/commit/498d1477271825356710836013ea8f3bc57b0e60))
- **compiler-vapor:** mark the child of a non-root Transition / KeepAlive ([a26cf4c](https://github.com/vuejs/vue-jsx-vapor/commit/a26cf4ced3714946ab7604d3c91d53582d0a65e2))

## [3.2.28](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.27...v3.2.28) (2026-10-18)

### Bug Fixes

- **compiler/vapor:** apply destructure defaults at their own level ([b08b8cf](https://github.com/vuejs/vue-jsx-vapor/commit/b08b8cf2229cabbe777522db2b00c40377996f03))
- **compiler/vdom:** emit string literals for dynamic slot keys ([4a674bc](https://github.com/vuejs/vue-jsx-vapor/commit/4a674bcb0c69473b572cdfa7803540217a87e644))
- **compiler:** ignore directives that have no expression ([f1d0609](https://github.com/vuejs/vue-jsx-vapor/commit/f1d060996126fe5e6acaf7e93147e970cfa755f0))

### Features

- **compiler:** return errors and warnings from transform ([854a2f0](https://github.com/vuejs/vue-jsx-vapor/commit/854a2f01dad5b3c60dd31b8e4d92e9c38d1eeecf))

## [3.2.27](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.26...v3.2.27) (2026-10-13)

# [3.3.0-rc.4](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.27...v3.3.0-rc.4) (2026-10-18)

- feat(runtime)!: type event handlers with native DOM events ([4954a4c](https://github.com/vuejs/vue-jsx-vapor/commit/4954a4c96352094bd0492bdc47b10f5319a2433e)), closes [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82) [#82](https://github.com/vuejs/vue-jsx-vapor/issues/82)

### Bug Fixes

- **compiler/vapor:** apply destructure defaults at their own level ([b08b8cf](https://github.com/vuejs/vue-jsx-vapor/commit/b08b8cf2229cabbe777522db2b00c40377996f03))
- **compiler/vdom:** emit string literals for dynamic slot keys ([4a674bc](https://github.com/vuejs/vue-jsx-vapor/commit/4a674bcb0c69473b572cdfa7803540217a87e644))
- **compiler:** ignore directives that have no expression ([f1d0609](https://github.com/vuejs/vue-jsx-vapor/commit/f1d060996126fe5e6acaf7e93147e970cfa755f0))

### Features

- **compiler:** return errors and warnings from transform ([81693b0](https://github.com/vuejs/vue-jsx-vapor/commit/81693b055ad909775838bb7d2a4d508f8f3aea2c))
- **compiler:** return errors and warnings from transform ([854a2f0](https://github.com/vuejs/vue-jsx-vapor/commit/854a2f01dad5b3c60dd31b8e4d92e9c38d1eeecf))

### BREAKING CHANGES

- event payload types no longer extend React's synthetic
  events. `BaseSyntheticEvent`, `SyntheticEvent`, `AbstractView` and
  `ModifierKey` are removed.

# [3.3.0-rc.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.26...v3.3.0-rc.3) (2026-10-03)

- feat(runtime)!: default inheritAttrs to false and use attrs as props for defineComponent ([40fb25b](https://github.com/vuejs/vue-jsx-vapor/commit/40fb25b8a3687a45349a86a10eea6c40a99ca3f9))

### Bug Fixes

- **compiler-vapor:** preserve special boolean values with .attr ([2a5914f](https://github.com/vuejs/vue-jsx-vapor/commit/2a5914fd0cbc625642b7bcd1b1fbc922daeff051))
- **compiler/vapor:** update insert function to use context helper for consistency ([79415dc](https://github.com/vuejs/vue-jsx-vapor/commit/79415dcd6608761854b76682b5918d7c126226c9))
- **runtime:** drop the template placeholder when setNodes inserts before the anchor ([e9178f6](https://github.com/vuejs/vue-jsx-vapor/commit/e9178f6018acdab2d236ec654a20f267cfd1539b))

### BREAKING CHANGES

- components relying on automatic attribute fallthrough must
  spread attrs themselves. Import the two helpers from vue-jsx or
  @vue-jsx/runtime; Vue's own defineComponent and defineVaporComponent
  are unchanged.

# [3.3.0-rc.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.25...v3.3.0-rc.2) (2026-09-19)

### Bug Fixes

- **compiler-vapor:** keep raw values on v-model value props ([abb1a28](https://github.com/vuejs/vue-jsx-vapor/commit/abb1a286e31700bb734454e8d4e2d93d03786aa0))
- **compiler-vapor:** preserve raw checkbox values with .attr ([640833a](https://github.com/vuejs/vue-jsx-vapor/commit/640833a73a4b677a17ab8db3fe45eccf796fecec))
- **compiler-vapor:** stabilize dynamic slot function references ([edebf7c](https://github.com/vuejs/vue-jsx-vapor/commit/edebf7cc233926c52e68d9663579eaeba02d8eca))
- **compiler/vapor:** hydrate missing text among element children ([fb6762f](https://github.com/vuejs/vue-jsx-vapor/commit/fb6762fedd9c3725afe427e76773ba91be533d81))
- **compiler/vapor:** ignore key on <template> slots ([8603db5](https://github.com/vuejs/vue-jsx-vapor/commit/8603db5658de822e8421d8e1c526b4715ed5e0eb))
- **compiler/vapor:** keep number literals on slot outlet props ([7ab23be](https://github.com/vuejs/vue-jsx-vapor/commit/7ab23be69e6b5bcfd2a05ee2b5afeab5eab99f82))
- **compiler/vapor:** keep the leading newline of pre and textarea ([8e0ac6a](https://github.com/vuejs/vue-jsx-vapor/commit/8e0ac6aa5eb60ae04c9306f6df5cb41a4c8eb50d))
- **compiler/vapor:** pass custom directive arguments as getters ([0c9e435](https://github.com/vuejs/vue-jsx-vapor/commit/0c9e435f96cee766a121217352026784d55dc3ff))
- **compiler/vapor:** preserve fragment ownership when hydrating empty ([1bf5416](https://github.com/vuejs/vue-jsx-vapor/commit/1bf5416429a6f2ba13f70fe104bbe636967b3677))
- **compiler/vapor:** process v-for callback parameter defaults ([85c1283](https://github.com/vuejs/vue-jsx-vapor/commit/85c128364316b477a54e3cecbfb94648921f22f2))
- **compiler/vapor:** resolve v-for aliases through their ast ([56b0109](https://github.com/vuejs/vue-jsx-vapor/commit/56b0109e6810ea4dc76de33dafe6d9f68f0ec8ff))
- **compiler/vapor:** set element text for textContent bindings ([92f6698](https://github.com/vuejs/vue-jsx-vapor/commit/92f66980efcb72f698b86cd5e04eba2b82e46ab0))
- **types:** correct infer slots for vue generate component ([23c626b](https://github.com/vuejs/vue-jsx-vapor/commit/23c626b851d2487d72e0ca957f2accc6a638bd71)), closes [#72](https://github.com/vuejs/vue-jsx-vapor/issues/72)

# [3.3.0-rc.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.24...v3.3.0-rc.1) (2026-09-13)

### Bug Fixes

- **compiler-vapor:** emit createElement-backed children nested in a ([e25739e](https://github.com/vuejs/vue-jsx-vapor/commit/e25739e7e34ef452c9f2f09c250b23752918ad01))
- **compiler/vapor:** create dynamic component element fallbacks in the ([46db99c](https://github.com/vuejs/vue-jsx-vapor/commit/46db99c8af5587d4893a4384c134f99e19571012))
- **compiler/vdom:** remove root Fragment text optimization ([b50d8a4](https://github.com/vuejs/vue-jsx-vapor/commit/b50d8a46a77ca6f06953b8ca63ea854786102dc9))
- **compiler:** declare package as ESM ([24cf4c8](https://github.com/vuejs/vue-jsx-vapor/commit/24cf4c8a4640016f77529f33b377807645c118bd))
- **types:** use any instead of Props for functional component ([06eaedd](https://github.com/vuejs/vue-jsx-vapor/commit/06eaedd5dc330acbdf815bdecf657ca96adc42dc)), closes [#70](https://github.com/vuejs/vue-jsx-vapor/issues/70)
- **types/eslint:** use FlatConfig instead of ClassicConfig ([48bed78](https://github.com/vuejs/vue-jsx-vapor/commit/48bed78a6a0127bfc3ecca696d260b06e288d966))
- **types:** correct native element ref and slot types ([3e61d81](https://github.com/vuejs/vue-jsx-vapor/commit/3e61d81d7d3ee181ff47585abd2ec8b41a337247))
- **types:** infer Vapor block type via conditional type ([40c6e8f](https://github.com/vuejs/vue-jsx-vapor/commit/40c6e8f30569df510d956b2c32ced699df83df96))
- **types:** preserve union component props ([2571d88](https://github.com/vuejs/vue-jsx-vapor/commit/2571d88f6cb7b9410d41d17895a5c62252a31024))
- **types:** use NodeChild instead of RenderResult for defineComponent ([819a48c](https://github.com/vuejs/vue-jsx-vapor/commit/819a48c95552f51a36f09b5530ab1f6bf8689075))
- **vapor:** correct v-once handling for components, slots and directives ([4d640b1](https://github.com/vuejs/vue-jsx-vapor/commit/4d640b11aa4b6e04d53b70bde2355b7f9537aa74))

# [3.3.0-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.3.0-beta.1) (2026-08-25)

### Features

- add vue-jsx package ([2b0cc1f](https://github.com/vuejs/vue-jsx-vapor/commit/2b0cc1ff18d2efb4e59a423d44e6abf677787d10))
- expose vue-jsx/vapor ([89322ee](https://github.com/vuejs/vue-jsx-vapor/commit/89322ee4ad91f03b24b0893e9032bf35cdf78ef0))

# [3.3.0-rc.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.26...v3.3.0-rc.3) (2026-10-03)

## [3.2.27](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.26...v3.2.27) (2026-10-13)

### Bug Fixes

- **compiler-vapor:** set the value of an input after its other props ([15f4264](https://github.com/vuejs/vue-jsx-vapor/commit/15f4264d2a6154e24bf51675b2d970055103abbc))
- **compiler/vapor:** assign to the member target when v-model object has ([1cb46b1](https://github.com/vuejs/vue-jsx-vapor/commit/1cb46b191b6771c6bdecc84315d3b62f14a1f76a))
- **compiler/vapor:** emit string literals for computed destructure keys ([587dad7](https://github.com/vuejs/vue-jsx-vapor/commit/587dad75982d482be544829e0e030f8c0657c5c6))
- **compiler/vapor:** keep dynamic slots beside static ones ([75e8d2d](https://github.com/vuejs/vue-jsx-vapor/commit/75e8d2dda0541a804bfdfcbd74b033fd6ef4cec5))
- **compiler/vapor:** pass a static style to components as an object like vdom ([97221a1](https://github.com/vuejs/vue-jsx-vapor/commit/97221a137787a7fbbabc1430ee5c7d3adf8e4eab))
- **compiler/vapor:** route string native on* bindings of html elements ([2ad8803](https://github.com/vuejs/vue-jsx-vapor/commit/2ad8803e544851cf82ae02487ea3cb565281bfa8))
- **compiler/vapor:** sync select values after option updates ([1dc48f4](https://github.com/vuejs/vue-jsx-vapor/commit/1dc48f4359d8160e91af5f9db8aa156ab33fd452))
- **compiler/vapor:** update insert function to use context helper for consistency ([5ca074b](https://github.com/vuejs/vue-jsx-vapor/commit/5ca074b7e59af0a818e51e058d384debcf84f17d))
- **compiler/vapor:** warn when onVue:* hooks on elements are ignored ([c263fd9](https://github.com/vuejs/vue-jsx-vapor/commit/c263fd9b0a8c434ce9256661b96543c6eab9619e))
- **compiler/vapor:** warn when v-memo is ignored ([eac10d2](https://github.com/vuejs/vue-jsx-vapor/commit/eac10d282abea43a058fd0989e102163a87a4016))
- **compiler:** report parser and semantic diagnostics instead of returning empty output ([#79](https://github.com/vuejs/vue-jsx-vapor/issues/79)) ([93e076b](https://github.com/vuejs/vue-jsx-vapor/commit/93e076b41bc6373afe5450cf414e216a7e3eb326))
- **runtime:** drop the template placeholder when setNodes inserts before the anchor ([4713909](https://github.com/vuejs/vue-jsx-vapor/commit/471390951bd96df31c719b5450d78b1c554912ee))

## [3.2.26](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.25...v3.2.26) (2026-10-03)

- feat(runtime)!: default inheritAttrs to false and use attrs as props for defineComponent ([40fb25b](https://github.com/vuejs/vue-jsx-vapor/commit/40fb25b8a3687a45349a86a10eea6c40a99ca3f9))

### Bug Fixes

- **compiler-vapor:** preserve special boolean values with .attr ([2a5914f](https://github.com/vuejs/vue-jsx-vapor/commit/2a5914fd0cbc625642b7bcd1b1fbc922daeff051))
- **compiler/vapor:** update insert function to use context helper for consistency ([79415dc](https://github.com/vuejs/vue-jsx-vapor/commit/79415dcd6608761854b76682b5918d7c126226c9))
- **runtime:** drop the template placeholder when setNodes inserts before the anchor ([e9178f6](https://github.com/vuejs/vue-jsx-vapor/commit/e9178f6018acdab2d236ec654a20f267cfd1539b))

### BREAKING CHANGES

- components relying on automatic attribute fallthrough must
  spread attrs themselves. Import the two helpers from vue-jsx or
  @vue-jsx/runtime; Vue's own defineComponent and defineVaporComponent
  are unchanged.

# [3.3.0-rc.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.25...v3.3.0-rc.2) (2026-09-19)

### Bug Fixes

- **compiler-vapor:** keep raw values on v-model value props ([abb1a28](https://github.com/vuejs/vue-jsx-vapor/commit/abb1a286e31700bb734454e8d4e2d93d03786aa0))
- **compiler-vapor:** preserve raw checkbox values with .attr ([640833a](https://github.com/vuejs/vue-jsx-vapor/commit/640833a73a4b677a17ab8db3fe45eccf796fecec))
- **compiler-vapor:** stabilize dynamic slot function references ([edebf7c](https://github.com/vuejs/vue-jsx-vapor/commit/edebf7cc233926c52e68d9663579eaeba02d8eca))
- **compiler/vapor:** hydrate missing text among element children ([fb6762f](https://github.com/vuejs/vue-jsx-vapor/commit/fb6762fedd9c3725afe427e76773ba91be533d81))
- **compiler/vapor:** ignore key on <template> slots ([8603db5](https://github.com/vuejs/vue-jsx-vapor/commit/8603db5658de822e8421d8e1c526b4715ed5e0eb))
- **compiler/vapor:** keep number literals on slot outlet props ([7ab23be](https://github.com/vuejs/vue-jsx-vapor/commit/7ab23be69e6b5bcfd2a05ee2b5afeab5eab99f82))
- **compiler/vapor:** keep the leading newline of pre and textarea ([8e0ac6a](https://github.com/vuejs/vue-jsx-vapor/commit/8e0ac6aa5eb60ae04c9306f6df5cb41a4c8eb50d))
- **compiler/vapor:** pass custom directive arguments as getters ([0c9e435](https://github.com/vuejs/vue-jsx-vapor/commit/0c9e435f96cee766a121217352026784d55dc3ff))
- **compiler/vapor:** preserve fragment ownership when hydrating empty ([1bf5416](https://github.com/vuejs/vue-jsx-vapor/commit/1bf5416429a6f2ba13f70fe104bbe636967b3677))
- **compiler/vapor:** process v-for callback parameter defaults ([85c1283](https://github.com/vuejs/vue-jsx-vapor/commit/85c128364316b477a54e3cecbfb94648921f22f2))
- **compiler/vapor:** resolve v-for aliases through their ast ([56b0109](https://github.com/vuejs/vue-jsx-vapor/commit/56b0109e6810ea4dc76de33dafe6d9f68f0ec8ff))
- **compiler/vapor:** set element text for textContent bindings ([92f6698](https://github.com/vuejs/vue-jsx-vapor/commit/92f66980efcb72f698b86cd5e04eba2b82e46ab0))
- **types:** correct infer slots for vue generate component ([23c626b](https://github.com/vuejs/vue-jsx-vapor/commit/23c626b851d2487d72e0ca957f2accc6a638bd71)), closes [#72](https://github.com/vuejs/vue-jsx-vapor/issues/72)

# [3.3.0-rc.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.24...v3.3.0-rc.1) (2026-09-13)

### Bug Fixes

- **compiler-vapor:** emit createElement-backed children nested in a ([e25739e](https://github.com/vuejs/vue-jsx-vapor/commit/e25739e7e34ef452c9f2f09c250b23752918ad01))
- **compiler/vapor:** create dynamic component element fallbacks in the ([46db99c](https://github.com/vuejs/vue-jsx-vapor/commit/46db99c8af5587d4893a4384c134f99e19571012))
- **compiler/vdom:** remove root Fragment text optimization ([b50d8a4](https://github.com/vuejs/vue-jsx-vapor/commit/b50d8a46a77ca6f06953b8ca63ea854786102dc9))
- **compiler:** declare package as ESM ([24cf4c8](https://github.com/vuejs/vue-jsx-vapor/commit/24cf4c8a4640016f77529f33b377807645c118bd))
- **types:** use any instead of Props for functional component ([06eaedd](https://github.com/vuejs/vue-jsx-vapor/commit/06eaedd5dc330acbdf815bdecf657ca96adc42dc)), closes [#70](https://github.com/vuejs/vue-jsx-vapor/issues/70)
- **types/eslint:** use FlatConfig instead of ClassicConfig ([48bed78](https://github.com/vuejs/vue-jsx-vapor/commit/48bed78a6a0127bfc3ecca696d260b06e288d966))
- **types:** correct native element ref and slot types ([3e61d81](https://github.com/vuejs/vue-jsx-vapor/commit/3e61d81d7d3ee181ff47585abd2ec8b41a337247))
- **types:** infer Vapor block type via conditional type ([40c6e8f](https://github.com/vuejs/vue-jsx-vapor/commit/40c6e8f30569df510d956b2c32ced699df83df96))
- **types:** preserve union component props ([2571d88](https://github.com/vuejs/vue-jsx-vapor/commit/2571d88f6cb7b9410d41d17895a5c62252a31024))
- **types:** use NodeChild instead of RenderResult for defineComponent ([819a48c](https://github.com/vuejs/vue-jsx-vapor/commit/819a48c95552f51a36f09b5530ab1f6bf8689075))
- **vapor:** correct v-once handling for components, slots and directives ([4d640b1](https://github.com/vuejs/vue-jsx-vapor/commit/4d640b11aa4b6e04d53b70bde2355b7f9537aa74))

# [3.3.0-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.3.0-beta.1) (2026-08-25)

### Features

- add vue-jsx package ([2b0cc1f](https://github.com/vuejs/vue-jsx-vapor/commit/2b0cc1ff18d2efb4e59a423d44e6abf677787d10))
- expose vue-jsx/vapor ([89322ee](https://github.com/vuejs/vue-jsx-vapor/commit/89322ee4ad91f03b24b0893e9032bf35cdf78ef0))

## [3.2.26](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.25...v3.2.26) (2026-10-03)

### Bug Fixes

- **compiler-vapor:** do not fold a constant prop the template string ([194347b](https://github.com/vuejs/vue-jsx-vapor/commit/194347b3762bbce7fbb7e40078af051421924948))
- **compiler/vapor:** detect svg elements by namespace in prop codegen ([ab98914](https://github.com/vuejs/vue-jsx-vapor/commit/ab9891486b7a2e03118509a19b4c4fc893984bd3))
- **compiler/vapor:** do not decode static attribute values and comments ([232bcae](https://github.com/vuejs/vue-jsx-vapor/commit/232bcae6bdff3cf2aa71fc7179f91083bb595fc2))
- **compiler/vapor:** do not fold a constant prop with no content ([589ed71](https://github.com/vuejs/vue-jsx-vapor/commit/589ed71bf3353218ab50724ac664a3522a1385a1))
- **compiler/vapor:** hydrate empty and lone nested v-if template ([f223544](https://github.com/vuejs/vue-jsx-vapor/commit/f2235441343833fc79522cf4d7c4b1314ae6c511))
- **compiler/vapor:** keep end tags at foreign scope boundaries ([7ec7bd8](https://github.com/vuejs/vue-jsx-vapor/commit/7ec7bd8ecdd784c072130377a06fc86510d58c15))
- **compiler/vapor:** keep end tags inside and around form elements- ([5e92834](https://github.com/vuejs/vue-jsx-vapor/commit/5e92834819d32617944f8f81eede5503e461b014))
- **compiler/vapor:** keep end tags of lists nested in list items ([413afcb](https://github.com/vuejs/vue-jsx-vapor/commit/413afcb8b7fea14114100103a3314f6dada17ef5))
- **compiler/vapor:** keep the .prop and .attr modifier on static prop ([a8553c9](https://github.com/vuejs/vue-jsx-vapor/commit/a8553c9fb5080f3c87e60da8591c60f79fd1cca6))
- **compiler/vapor:** let v-if and v-for slots override unconditional ([5e7a61c](https://github.com/vuejs/vue-jsx-vapor/commit/5e7a61cb53d7d77400b686c0a9bccd4ff52100b3))
- **compiler/vapor:** merge a root's own listeners with the fallthrough ([adfa7ce](https://github.com/vuejs/vue-jsx-vapor/commit/adfa7ce49b5a5bd779a3b70102fa7cc0c62d664e))
- **compiler/vapor:** propagate component root through KeepAlive ([2e88a21](https://github.com/vuejs/vue-jsx-vapor/commit/2e88a211674e1c3c0e6195d44e76e5d4f67fb496))
- **compiler/vapor:** register same-element listeners after v-model ([4356f25](https://github.com/vuejs/vue-jsx-vapor/commit/4356f25141b9283d55ea8e8a05b3866963436f75))
- **compiler/vapor:** restore KeepAlive components by explicit key ([a2a0147](https://github.com/vuejs/vue-jsx-vapor/commit/a2a0147e6ef0038006413cc1ae9faf6e9fca17f7))
- **compiler/vapor:** write static key bindings during hydration like ([dbfba6f](https://github.com/vuejs/vue-jsx-vapor/commit/dbfba6f700a9e9f10d6afa0e96f9607a83086fab))
- **macros/volar:** remove defineComponent alias ([cce33e0](https://github.com/vuejs/vue-jsx-vapor/commit/cce33e0e10c98e229101dd01be67207cfd271b42)), closes [#76](https://github.com/vuejs/vue-jsx-vapor/issues/76)
- **runtime:** prevent HMR registration outside Vue ([d9d1610](https://github.com/vuejs/vue-jsx-vapor/commit/d9d16108b23d2a99b18f39fabef6f191e1caf510)), closes [#77](https://github.com/vuejs/vue-jsx-vapor/issues/77)

### Features

- **runtime/hmr:** support HMR for plain function components ([b949ff5](https://github.com/vuejs/vue-jsx-vapor/commit/b949ff5e1f57f71979c697a9a79afa03c2aec829))

## [3.2.25](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.24...v3.2.25) (2026-09-19)

## [3.2.25](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.24...v3.2.25) (2026-09-19)

### Bug Fixes

- **compiler-vapor:** keep raw values on v-model value props ([062f7d1](https://github.com/vuejs/vue-jsx-vapor/commit/062f7d1142278658c5d8dc7a2c6287a348938eb8))
- **compiler-vapor:** preserve raw checkbox values with .attr ([b503fb9](https://github.com/vuejs/vue-jsx-vapor/commit/b503fb9fe33036803227abafea6cb8d50b4bf44f))
- **compiler-vapor:** preserve special boolean values with .attr ([dca27ac](https://github.com/vuejs/vue-jsx-vapor/commit/dca27ac828662300d4b77ef07b6a3bf03f25f20f))
- **compiler-vapor:** stabilize dynamic slot function references ([6feaa7a](https://github.com/vuejs/vue-jsx-vapor/commit/6feaa7a35b840a49084fe2cdd50c231029527c31))
- **compiler/vapor:** hydrate missing text among element children ([9c56b87](https://github.com/vuejs/vue-jsx-vapor/commit/9c56b87e8e81c0eb3f41d53b5fd56001ef7446b5))
- **compiler/vapor:** ignore key on <template> slots ([ebe1816](https://github.com/vuejs/vue-jsx-vapor/commit/ebe1816cbf1bd5cbbcb6ffd463653b088690ac8e))
- **compiler/vapor:** keep number literals on slot outlet props ([c7d0afe](https://github.com/vuejs/vue-jsx-vapor/commit/c7d0afe2527a003b69e4124cb08eb0a650a1c1ed))
- **compiler/vapor:** keep the leading newline of pre and textarea- ([1a9fdce](https://github.com/vuejs/vue-jsx-vapor/commit/1a9fdce33fd7042d456416ebe650cccb67ce9649))
- **compiler/vapor:** pass custom directive arguments as getters ([8e8035d](https://github.com/vuejs/vue-jsx-vapor/commit/8e8035d4f31e8b77e3ca1767502d4cfc91389d0a))
- **compiler/vapor:** preserve fragment ownership when hydrating empty ([171c52a](https://github.com/vuejs/vue-jsx-vapor/commit/171c52a8003068f036efd8ae5005494793fd2a01))
- **compiler/vapor:** process v-for callback parameter defaults ([5b9cf0a](https://github.com/vuejs/vue-jsx-vapor/commit/5b9cf0a8e832e0559691873510bb3a1f359af288))
- **compiler/vapor:** resolve v-for aliases through their ast ([1d06812](https://github.com/vuejs/vue-jsx-vapor/commit/1d06812feecacdebc988b058dfbc9f44b4859fff))
- **compiler/vapor:** set element text for textContent bindings- [#15511](https://github.com/vuejs/vue-jsx-vapor/issues/15511) ([3023361](https://github.com/vuejs/vue-jsx-vapor/commit/302336121f1e4d3b133b2e3bf4d32ffef845df16))
- **types:** add ElementAttributesProperty to JSX global namespace ([#74](https://github.com/vuejs/vue-jsx-vapor/issues/74)) ([a714ff0](https://github.com/vuejs/vue-jsx-vapor/commit/a714ff03c8b4d004059f3eb8576fa038579d8392))
- **volar:** resolve type error with v-slot directive ([015a18b](https://github.com/vuejs/vue-jsx-vapor/commit/015a18bdbf638de83bf0ff5a3b0b96d0c60e1b30)), closes [#72](https://github.com/vuejs/vue-jsx-vapor/issues/72)

## [3.2.24](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.23...v3.2.24) (2026-09-13)

### Bug Fixes

- **compiler-vapor:** emit createElement-backed children nested in a ([bdcc64d](https://github.com/vuejs/vue-jsx-vapor/commit/bdcc64d84e5109dacce917effcbecce90a44d75e))
- **compiler/vapor:** create dynamic component element fallbacks in the ([0c3a875](https://github.com/vuejs/vue-jsx-vapor/commit/0c3a875cb4d7a6259c1b832285f711c6c5c50ff2))
- **types:** use any instead of Props for functional component ([a12b456](https://github.com/vuejs/vue-jsx-vapor/commit/a12b456b523763d070bac6eea9585f41a2f1b93c)), closes [#70](https://github.com/vuejs/vue-jsx-vapor/issues/70)
- **types/eslint:** use FlatConfig instead of ClassicConfig ([03c4745](https://github.com/vuejs/vue-jsx-vapor/commit/03c474532d4482d3a61c3e758f5667827a7bd6c5))
- **types:** infer Vapor block type via conditional type ([c7fceb4](https://github.com/vuejs/vue-jsx-vapor/commit/c7fceb47c1efd5a005f01e7604eff4694fd205c0))
- **types:** populate JSX global namespace ([b70efaf](https://github.com/vuejs/vue-jsx-vapor/commit/b70efafd45303fb333bf761584ff9c6b8f2e7fb9))
- **vapor:** correct v-once handling for components, slots and directives ([bfa163d](https://github.com/vuejs/vue-jsx-vapor/commit/bfa163de55930b4f1f108ac80f6c6aecc727bd88))

## [3.2.23](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.2.23) (2026-09-04)

### Bug Fixes

- **compiler-vapor:** keep raw values on v-model value props ([abb1a28](https://github.com/vuejs/vue-jsx-vapor/commit/abb1a286e31700bb734454e8d4e2d93d03786aa0))
- **compiler-vapor:** preserve raw checkbox values with .attr ([640833a](https://github.com/vuejs/vue-jsx-vapor/commit/640833a73a4b677a17ab8db3fe45eccf796fecec))
- **compiler-vapor:** stabilize dynamic slot function references ([edebf7c](https://github.com/vuejs/vue-jsx-vapor/commit/edebf7cc233926c52e68d9663579eaeba02d8eca))
- **compiler/vapor:** hydrate missing text among element children ([fb6762f](https://github.com/vuejs/vue-jsx-vapor/commit/fb6762fedd9c3725afe427e76773ba91be533d81))
- **compiler/vapor:** ignore key on <template> slots ([8603db5](https://github.com/vuejs/vue-jsx-vapor/commit/8603db5658de822e8421d8e1c526b4715ed5e0eb))
- **compiler/vapor:** keep number literals on slot outlet props ([7ab23be](https://github.com/vuejs/vue-jsx-vapor/commit/7ab23be69e6b5bcfd2a05ee2b5afeab5eab99f82))
- **compiler/vapor:** keep the leading newline of pre and textarea ([8e0ac6a](https://github.com/vuejs/vue-jsx-vapor/commit/8e0ac6aa5eb60ae04c9306f6df5cb41a4c8eb50d))
- **compiler/vapor:** pass custom directive arguments as getters ([0c9e435](https://github.com/vuejs/vue-jsx-vapor/commit/0c9e435f96cee766a121217352026784d55dc3ff))
- **compiler/vapor:** preserve fragment ownership when hydrating empty ([1bf5416](https://github.com/vuejs/vue-jsx-vapor/commit/1bf5416429a6f2ba13f70fe104bbe636967b3677))
- **compiler/vapor:** process v-for callback parameter defaults ([85c1283](https://github.com/vuejs/vue-jsx-vapor/commit/85c128364316b477a54e3cecbfb94648921f22f2))
- **compiler/vapor:** resolve v-for aliases through their ast ([56b0109](https://github.com/vuejs/vue-jsx-vapor/commit/56b0109e6810ea4dc76de33dafe6d9f68f0ec8ff))
- **compiler/vapor:** set element text for textContent bindings ([92f6698](https://github.com/vuejs/vue-jsx-vapor/commit/92f66980efcb72f698b86cd5e04eba2b82e46ab0))
- **types:** correct infer slots for vue generate component ([23c626b](https://github.com/vuejs/vue-jsx-vapor/commit/23c626b851d2487d72e0ca957f2accc6a638bd71)), closes [#72](https://github.com/vuejs/vue-jsx-vapor/issues/72)

# [3.3.0-rc.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.23...v3.3.0-rc.1) (2026-09-13)

### Bug Fixes

- **compiler-vapor:** emit createElement-backed children nested in a ([e25739e](https://github.com/vuejs/vue-jsx-vapor/commit/e25739e7e34ef452c9f2f09c250b23752918ad01))
- **compiler/vapor:** create dynamic component element fallbacks in the ([46db99c](https://github.com/vuejs/vue-jsx-vapor/commit/46db99c8af5587d4893a4384c134f99e19571012))
- **compiler/vdom:** remove root Fragment text optimization ([b50d8a4](https://github.com/vuejs/vue-jsx-vapor/commit/b50d8a46a77ca6f06953b8ca63ea854786102dc9))
- **compiler:** declare package as ESM ([24cf4c8](https://github.com/vuejs/vue-jsx-vapor/commit/24cf4c8a4640016f77529f33b377807645c118bd))
- **types:** use any instead of Props for functional component ([06eaedd](https://github.com/vuejs/vue-jsx-vapor/commit/06eaedd5dc330acbdf815bdecf657ca96adc42dc)), closes [#70](https://github.com/vuejs/vue-jsx-vapor/issues/70)
- **types/eslint:** use FlatConfig instead of ClassicConfig ([48bed78](https://github.com/vuejs/vue-jsx-vapor/commit/48bed78a6a0127bfc3ecca696d260b06e288d966))
- **types:** correct native element ref and slot types ([3e61d81](https://github.com/vuejs/vue-jsx-vapor/commit/3e61d81d7d3ee181ff47585abd2ec8b41a337247))
- **types:** infer Vapor block type via conditional type ([40c6e8f](https://github.com/vuejs/vue-jsx-vapor/commit/40c6e8f30569df510d956b2c32ced699df83df96))
- **types:** preserve union component props ([2571d88](https://github.com/vuejs/vue-jsx-vapor/commit/2571d88f6cb7b9410d41d17895a5c62252a31024))
- **types:** use NodeChild instead of RenderResult for defineComponent ([819a48c](https://github.com/vuejs/vue-jsx-vapor/commit/819a48c95552f51a36f09b5530ab1f6bf8689075))
- **vapor:** correct v-once handling for components, slots and directives ([4d640b1](https://github.com/vuejs/vue-jsx-vapor/commit/4d640b11aa4b6e04d53b70bde2355b7f9537aa74))

# [3.3.0-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.3.0-beta.1) (2026-08-25)

### Features

- add vue-jsx package ([2b0cc1f](https://github.com/vuejs/vue-jsx-vapor/commit/2b0cc1ff18d2efb4e59a423d44e6abf677787d10))
- expose vue-jsx/vapor ([89322ee](https://github.com/vuejs/vue-jsx-vapor/commit/89322ee4ad91f03b24b0893e9032bf35cdf78ef0))

# [3.3.0-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.3.0-beta.1) (2026-08-25)

### Features

- add vue-jsx package ([2b0cc1f](https://github.com/vuejs/vue-jsx-vapor/commit/2b0cc1ff18d2efb4e59a423d44e6abf677787d10))
- expose vue-jsx/vapor ([89322ee](https://github.com/vuejs/vue-jsx-vapor/commit/89322ee4ad91f03b24b0893e9032bf35cdf78ef0))

## [3.2.23](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.22...v3.2.23) (2026-09-04)

### Bug Fixes

- **runtime-vapor:** resolve hydration anchors by SSR fragment range ([832c809](https://github.com/vuejs/vue-jsx-vapor/commit/832c8092d4fa19187bf4cb8ff49afe5858e4d446))
- **types:** correct native element ref and slot types ([39a0c93](https://github.com/vuejs/vue-jsx-vapor/commit/39a0c93944cd42af51ef45e246f15525c14e6202))
- **types:** preserve union component props ([74c8000](https://github.com/vuejs/vue-jsx-vapor/commit/74c8000f76952f38f62227de4970ab279a6c8e1d)), closes [#67](https://github.com/vuejs/vue-jsx-vapor/issues/67)
- **types:** use NodeChild instead of RenderResult for defineComponent ([cd45754](https://github.com/vuejs/vue-jsx-vapor/commit/cd45754bc73973024da57c36d899ef76aa17afc0))

## [3.2.22](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.21...v3.2.22) (2026-08-23)

### Bug Fixes

- **compiler-vapor:** propagate component root through Transition ([ee86bb9](https://github.com/vuejs/vue-jsx-vapor/commit/ee86bb9a58475eba34a018b24244b76d004523e6))
- **compiler/vdom:** prevent caching identity-valued events ([9a1e9d3](https://github.com/vuejs/vue-jsx-vapor/commit/9a1e9d3539f4f36eaa6648965888dea3c00e1c93))
- **compiler:** remove reuseWorker for REPL running ([1de884c](https://github.com/vuejs/vue-jsx-vapor/commit/1de884cc0189db6b3a7183d4d82a66d813b3c81a))
- **types:** normalize slot return types to NodeChild ([5607749](https://github.com/vuejs/vue-jsx-vapor/commit/5607749b864ddcefdd8c15717427f6a411dfeed6)), closes [#65](https://github.com/vuejs/vue-jsx-vapor/issues/65)
- **vapor:** preserve dynamic v-for slot state ([e58ff8a](https://github.com/vuejs/vue-jsx-vapor/commit/e58ff8a4f2204ebbb6e568adf4e96a1d648deaad))

### Features

- **compiler/vdom:** add mergeProps option ([d3e587f](https://github.com/vuejs/vue-jsx-vapor/commit/d3e587fa2e5a3349380b43b5bea2311e272e94a1))

## [3.2.21](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.20...v3.2.21) (2026-08-15)

### Bug Fixes

- **compiler-vapor:** keep the space after a quoted attribute value ([522c764](https://github.com/vuejs/vue-jsx-vapor/commit/522c764b0bd2e56f8ea150bef140bbef0d01a6af))
- **compiler-vapor:** preserve modifiers on merged event handlers ([560e8a6](https://github.com/vuejs/vue-jsx-vapor/commit/560e8a651467779fe65842ed8aa85779ede3e29c))
- **compiler/vapor:** align component v-text and v-html with vdom ([7c8798d](https://github.com/vuejs/vue-jsx-vapor/commit/7c8798d1e0df397defdc2fb00c69ba5259252689))
- **compiler/vapor:** generate v-model after prop effects ([355043c](https://github.com/vuejs/vue-jsx-vapor/commit/355043ca4d302ba6caad010ed94d70319efa5762))
- **compiler/vapor:** handle keyed slot roots ([def0a19](https://github.com/vuejs/vue-jsx-vapor/commit/def0a19e0dc08e8a9bdb00b8346ec39d0c5f43ab))
- **compiler/vapor:** mark forwarded root slot outlets ([b4855e8](https://github.com/vuejs/vue-jsx-vapor/commit/b4855e891928de935b1e8c0c46d8ed32ca358471))
- **compiler/vapor:** resolve fallback across multiple slot roots ([f5ef704](https://github.com/vuejs/vue-jsx-vapor/commit/f5ef704fa84598843cefca5d61ff3e4d19c108b0))
- **compiler/vdom:** preserve vnode lifecycle in stable v-for ([9395483](https://github.com/vuejs/vue-jsx-vapor/commit/9395483daf275ccece3c833cf961ff122107c557))

### Features

- **compiler-vapor:** make event delegation opt-in ([817e137](https://github.com/vuejs/vue-jsx-vapor/commit/817e137c2847c7e4cca7d283637660f176060453))

## [3.2.20](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.19...v3.2.20) (2026-08-09)

### Bug Fixes

- **macros/define-style:** prevent convert url to comment ([1d1be58](https://github.com/vuejs/vue-jsx-vapor/commit/1d1be5875745c90b538d8810442ee6e8f5b1296e)), closes [#61](https://github.com/vuejs/vue-jsx-vapor/issues/61)
- **macros:** resolve compile error in `defineExpose` ([#62](https://github.com/vuejs/vue-jsx-vapor/issues/62)) ([05b2a47](https://github.com/vuejs/vue-jsx-vapor/commit/05b2a474fc38b5d23c065a6b3ae117c29e0d3786))

### Features

- **types:** support infer ref and v-slots type ([80e15a9](https://github.com/vuejs/vue-jsx-vapor/commit/80e15a9c3e5f2ea560f869beeea735395ed673fc))

## [3.2.19](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.18...v3.2.19) (2026-07-19)

### Bug Fixes

- **compiler-core:** avoid leaking slot branch keys ([c2fd5b6](https://github.com/vuejs/vue-jsx-vapor/commit/c2fd5b65772b82ed6cf153649b854bf9e9500add))
- **compiler-vapor:** avoid non-stable slots for stable root siblings ([9cc0c27](https://github.com/vuejs/vue-jsx-vapor/commit/9cc0c27a596988fb0b623297edb4ca6f2fe3a773))
- **compiler-vapor:** avoid slot-root tracking for slot outlets ([9d1b992](https://github.com/vuejs/vue-jsx-vapor/commit/9d1b9923b4c66cc58fd2481c1b92ce727340f703))
- **compiler-vapor:** keep stable slot roots on fast path ([b65134b](https://github.com/vuejs/vue-jsx-vapor/commit/b65134bda5d9dec9da4dcfc0b9a7ce5b97581b00))
- **compiler-vapor:** track forwarded slot fallback validity ([4055cd0](https://github.com/vuejs/vue-jsx-vapor/commit/4055cd0051d3c29c86a8646c409cebc1e9fd0e37))
- **compiler/vapor:** only mark flag for root-block ([8f1b9a4](https://github.com/vuejs/vue-jsx-vapor/commit/8f1b9a4a12da31554a9844207cb551647ab69948))
- **macros/volar:** correct modifiers name for defineModel ([7228e48](https://github.com/vuejs/vue-jsx-vapor/commit/7228e4871fd9e51c8adafc2c506840e80c94ffb6))
- **vapor:** handle v-if and v-show on transition roots ([a2b0b0a](https://github.com/vuejs/vue-jsx-vapor/commit/a2b0b0a0365c0153a2fad3e6ca14f83fb0a9083d))

### Features

- support array arguments for directive ([23ab3f6](https://github.com/vuejs/vue-jsx-vapor/commit/23ab3f600f52f5205b20f76ff83a4f9a2fc583a5))

### Performance Improvements

- **compiler/vapor:** avoid redundant text run slicing ([6138fa7](https://github.com/vuejs/vue-jsx-vapor/commit/6138fa788e73fe4d7f994dfd970e5aa5f2a9c482))

## [3.2.18](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.16...v3.2.18) (2026-07-05)

### Bug Fixes

- **compiler-vapor:** align click modifier normalization with vdom ([74fafc2](https://github.com/vuejs/vue-jsx-vapor/commit/74fafc2813eb811c0eb9f5208a21a578b11922b7))
- **compiler-vapor:** quote native v-model modifier keys ([758a8b8](https://github.com/vuejs/vue-jsx-vapor/commit/758a8b861ade84e2a91dfa1d7781e8c9eb2cc37e))
- **compiler/vapor:** correct createSelector helper name ([87569ad](https://github.com/vuejs/vue-jsx-vapor/commit/87569ade4d7429e8a85f3b117630d94c050d9f62))
- **compiler/vapor:** prevent generate duplicate key ([46e81c9](https://github.com/vuejs/vue-jsx-vapor/commit/46e81c9f965f9db949af331250cf73af351a2857))
- **compiler/vapor:** report slot v-else without adjacent v-if ([b38d697](https://github.com/vuejs/vue-jsx-vapor/commit/b38d6975dba41c053d08770dad59ea0fb55e4950))
- **compiler/vapor:** return empty blocks for empty output ([1a46408](https://github.com/vuejs/vue-jsx-vapor/commit/1a46408b1c7d5710e77620ac2924abed83e92f37))
- **compiler/vdom:** identify slots in nested component should be dynamic ([9dddc83](https://github.com/vuejs/vue-jsx-vapor/commit/9dddc830df25860bd00cd1c920dc500adcbf6985))
- **compiler/vdom:** isolator component should use dynamic slots ([414a3d5](https://github.com/vuejs/vue-jsx-vapor/commit/414a3d5614f96713ed97e7f15e2fc54332208898))
- **compiler/vdom:** mark components with dynamic props as block ([0954004](https://github.com/vuejs/vue-jsx-vapor/commit/095400411c98071ce804794e0b15ffec7f63b6be))
- **compiler/vdom:** prevent handling children slots when using v-slots ([a958a5e](https://github.com/vuejs/vue-jsx-vapor/commit/a958a5ee1dc6afec5e9bb9db7ad48031ab53d7d8))
- **compiler/vdom:** prevent reassigning root element causing maximum ([93c0c4e](https://github.com/vuejs/vue-jsx-vapor/commit/93c0c4e12c249d2cd03458bcfe54267f0ba26794))

### Features

- **compiler/vapor:** fold constant native bindings into templates ([ae3d018](https://github.com/vuejs/vue-jsx-vapor/commit/ae3d018a81ffd51035deb12b3c7438df595d5fdc))
- **compiler/vapor:** support dynamic slots for object slots ([47ec717](https://github.com/vuejs/vue-jsx-vapor/commit/47ec7171d88425789ab04c094d0e58f7550d7fe3))
- **compiler:** handle $slots.default as slot element ([df1580d](https://github.com/vuejs/vue-jsx-vapor/commit/df1580d8341e68d29f72112f47d428ede49f3a8c))
- support identify slots ([dbe2fed](https://github.com/vuejs/vue-jsx-vapor/commit/dbe2fed3c2e71144bdc1c84e54a7c72ab6143333))

### Performance Improvements

- **compiler-vapor:** omit redundant nthChild logical index ([320da95](https://github.com/vuejs/vue-jsx-vapor/commit/320da9547bcd9c84268c544b2abe9e8b2a607df7))
- **compiler/vapor:** allow direct values in dynamic prop sources ([b6cf4c0](https://github.com/vuejs/vue-jsx-vapor/commit/b6cf4c098d94fd69f78c665c88f2ec8705a2b233))
- **compiler/vapor:** emit v-model modifiers as direct values ([7c57801](https://github.com/vuejs/vue-jsx-vapor/commit/7c578010b04356c2d2ce375a6bd64549df7eb87e))
- **compiler/vapor:** inline single-use DOM lookup placeholders ([e23dc74](https://github.com/vuejs/vue-jsx-vapor/commit/e23dc74e4bec995aeadc41ad0a94d88cdbc5d144))
- **compiler/vapor:** reduce v-if branch scope overhead ([e4a9a9b](https://github.com/vuejs/vue-jsx-vapor/commit/e4a9a9bf04da8776882b07a8f489656ba941fe44))
- **compiler/vapor:** skip SlotFragment for stable slot fallback ([8b930ce](https://github.com/vuejs/vue-jsx-vapor/commit/8b930ce39d38a0c735ffe3982db0bfa64b25f770))
- **compiler/vapor:** specialize v-for block operations ([ec4aa00](https://github.com/vuejs/vue-jsx-vapor/commit/ec4aa000daff6e1ef522ac6e30719724c32da476))
- **compiler/vapor:** use onBinding helper for reactive events ([25eba17](https://github.com/vuejs/vue-jsx-vapor/commit/25eba175780cbaf00ccf389e2044f3691d6a8b60))

### Reverts

- **compiler/vapor:** handle $slots.default as slot element ([86f8990](https://github.com/vuejs/vue-jsx-vapor/commit/86f8990732ec2ebfb114f011b6d288116ae2b3ce))
- remove vuetify CI ([cf47052](https://github.com/vuejs/vue-jsx-vapor/commit/cf47052a304c4bd43e169478aa170e5b7c6ff1f2))

## [3.2.17](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.16...v3.2.17) (2026-06-14)

### Bug Fixes

- **compiler-vapor:** align click modifier normalization with vdom ([74fafc2](https://github.com/vuejs/vue-jsx-vapor/commit/74fafc2813eb811c0eb9f5208a21a578b11922b7))
- **compiler/vapor:** correct createSelector helper name ([87569ad](https://github.com/vuejs/vue-jsx-vapor/commit/87569ade4d7429e8a85f3b117630d94c050d9f62))
- **compiler/vapor:** prevent generate duplicate key ([46e81c9](https://github.com/vuejs/vue-jsx-vapor/commit/46e81c9f965f9db949af331250cf73af351a2857))

### Features

- **compiler/vapor:** fold constant native bindings into templates ([ae3d018](https://github.com/vuejs/vue-jsx-vapor/commit/ae3d018a81ffd51035deb12b3c7438df595d5fdc))

### Performance Improvements

- **compiler-vapor:** omit redundant nthChild logical index ([320da95](https://github.com/vuejs/vue-jsx-vapor/commit/320da9547bcd9c84268c544b2abe9e8b2a607df7))
- **compiler/vapor:** allow direct values in dynamic prop sources ([b6cf4c0](https://github.com/vuejs/vue-jsx-vapor/commit/b6cf4c098d94fd69f78c665c88f2ec8705a2b233))
- **compiler/vapor:** emit v-model modifiers as direct values ([7c57801](https://github.com/vuejs/vue-jsx-vapor/commit/7c578010b04356c2d2ce375a6bd64549df7eb87e))
- **compiler/vapor:** inline single-use DOM lookup placeholders ([e23dc74](https://github.com/vuejs/vue-jsx-vapor/commit/e23dc74e4bec995aeadc41ad0a94d88cdbc5d144))
- **compiler/vapor:** reduce v-if branch scope overhead ([e4a9a9b](https://github.com/vuejs/vue-jsx-vapor/commit/e4a9a9bf04da8776882b07a8f489656ba941fe44))
- **compiler/vapor:** specialize v-for block operations ([ec4aa00](https://github.com/vuejs/vue-jsx-vapor/commit/ec4aa000daff6e1ef522ac6e30719724c32da476))
- **compiler/vapor:** use onBinding helper for reactive events ([25eba17](https://github.com/vuejs/vue-jsx-vapor/commit/25eba175780cbaf00ccf389e2044f3691d6a8b60))

### Reverts

- remove vuetify CI ([cf47052](https://github.com/vuejs/vue-jsx-vapor/commit/cf47052a304c4bd43e169478aa170e5b7c6ff1f2))

## [3.2.16](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.15...v3.2.16) (2026-06-06)

### Bug Fixes

- **compiler/vapor:** emit dynamic component handlers directly ([08b9efa](https://github.com/vuejs/vue-jsx-vapor/commit/08b9efac20ce424bad1575c2677b5f179bda924a))
- **compiler/vapor:** use identify instead of string_literal for ([293db26](https://github.com/vuejs/vue-jsx-vapor/commit/293db26f9b3232ed75ed14b8ab6e47be624ec19f))

### Performance Improvements

- **compiler/vapor:** encode template options as flags ([333dbff](https://github.com/vuejs/vue-jsx-vapor/commit/333dbff51b325e6f9b087d72e06004554a424261))
- **compiler/vapor:** inline static component literal props ([8aa7bfc](https://github.com/vuejs/vue-jsx-vapor/commit/8aa7bfcbc09505f92809eb6fcde7de23bef814b2))

## [3.2.15](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.14...v3.2.15) (2026-06-06)

### Bug Fixes

- **compiler/vapor:** bind dynamic slot sources to owner ([1419092](https://github.com/vuejs/vue-jsx-vapor/commit/141909289fa186bb21015358a17a4270c7b56cd9))
- **compiler/vapor:** normalize vue vnode hook listeners ([d3a931c](https://github.com/vuejs/vue-jsx-vapor/commit/d3a931c1509d8ac1d03fba0553ab5f69df6b50e6))
- **compiler/vapor:** preserve close tags across template abbreviation ([f11ae18](https://github.com/vuejs/vue-jsx-vapor/commit/f11ae18831d98979373f13bd1f4a967d0394c7a6))
- **compiler/vapor:** preserve hydration cursor for nested insertions ([70aaa1d](https://github.com/vuejs/vue-jsx-vapor/commit/70aaa1dfc30bee348a9e76c3d498dcee0878211c))
- **compiler/vapor:** preserve useId evaluation order before dynamic ([34c8016](https://github.com/vuejs/vue-jsx-vapor/commit/34c80167e10ad4d9798250b59bf4d9b29fb26fdb))
- **compiler/vapor:** track close tags during template abbreviation ([8f3aa22](https://github.com/vuejs/vue-jsx-vapor/commit/8f3aa22e5265208ddbed09ec40bbbdd353bf7ccb))
- **compiler/vdom:** avoid generating patch flags and createElementVNode ([78de9a7](https://github.com/vuejs/vue-jsx-vapor/commit/78de9a7969004159086b5028c0074066df82c2e8))
- **compiler/vdom:** generate keys for JSX inside control flow ([f848304](https://github.com/vuejs/vue-jsx-vapor/commit/f848304c354800c5422d85137ce24d98718faebb))
- **compiler:** allow deduped props ([f5d7437](https://github.com/vuejs/vue-jsx-vapor/commit/f5d74378922052cc3eefb1a4781acc3b6fc7aa12))

### Features

- **compiler:** add static template hydration fast path ([eb23b35](https://github.com/vuejs/vue-jsx-vapor/commit/eb23b35631041602170a8b8ca2e156fc1a79d72d))

### Performance Improvements

- **compiler/vapor:** add fast path for static class names ([cf94787](https://github.com/vuejs/vue-jsx-vapor/commit/cf94787498780549ca776bc8d965b53c75e33413))

## [3.2.14](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.13...v3.2.14) (2026-05-08)

### Bug Fixes

- **volar:** CJS default re-bundler ([7dc7aa3](https://github.com/vuejs/vue-jsx-vapor/commit/7dc7aa3dc594a0b04e5bdfd8e8de18ac67e099d5)), closes [#57](https://github.com/vuejs/vue-jsx-vapor/issues/57)

## [3.2.13](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.12...v3.2.13) (2026-05-05)

### Bug Fixes

- **compiler:** handle namespaced props correctly ([f6520ae](https://github.com/vuejs/vue-jsx-vapor/commit/f6520aebdd631dff232e99c23e07dea4e2a2c234))

### Features

- add rsbuild plugin ([368e8ce](https://github.com/vuejs/vue-jsx-vapor/commit/368e8ce87334911b1598ac4f8258adb6cb9fd305))
- **compiler:** v-slots and children co-usage ([1f30eb6](https://github.com/vuejs/vue-jsx-vapor/commit/1f30eb6e575c334af6ef1b896712d932feb98b35))

## [3.2.12](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.11...v3.2.12) (2026-05-03)

### Bug Fixes

- **transition:** handle transition appear with slotted v-show at runtime ([aed4948](https://github.com/vuejs/vue-jsx-vapor/commit/aed49486f622a8eb605deea0c49aef25680e0364))
- **types:** make generics with runtime props in defineVaporComponent ([778b0d0](https://github.com/vuejs/vue-jsx-vapor/commit/778b0d0630302fc9487e5e00da75bb803a433cc1)), closes [#13119](https://github.com/vuejs/vue-jsx-vapor/issues/13119)

## [3.2.11](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.10...v3.2.11) (2026-04-27)

### Bug Fixes

- **compiler/vdom:** allow stable slotFlag in For component ([8ec92e6](https://github.com/vuejs/vue-jsx-vapor/commit/8ec92e6438f94ffef2fc8a6c20f89a3914bcb86f))
- **runtime/props:** prevent unref prop for useFullProps ([8022677](https://github.com/vuejs/vue-jsx-vapor/commit/8022677c7a1fb8eb629e6aa3575873af22cae787))

### Features

- introduce For component ([b96bb43](https://github.com/vuejs/vue-jsx-vapor/commit/b96bb43d5438be302264c93eaeff73749c4d9714))
- **runtime/vapor:** introduce VaporFor component ([d3afd52](https://github.com/vuejs/vue-jsx-vapor/commit/d3afd529e4087e44f356b392332d54f412d7ed7d))
- **runtime:** export SlotsToProps type ([fda5c82](https://github.com/vuejs/vue-jsx-vapor/commit/fda5c8255b3135b6af06e78c2b893a408836a76c))

## [3.2.10](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.9...v3.2.10) (2026-04-15)

### Features

- **runtime:** infer Exposed type for defineComponent ([9b9dc62](https://github.com/vuejs/vue-jsx-vapor/commit/9b9dc622120f9894843dab2a8c823ed2813f97c3))

## [3.2.9](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.8...v3.2.9) (2026-04-04)

### Bug Fixes

- **compiler/vdom:** cleanup scope identifiers and improve slot tracking ([1ae1239](https://github.com/vuejs/vue-jsx-vapor/commit/1ae12395598b835c85140b1af104931873a80d3f))
- **compiler/vdom:** should optimize in optional defineComponent ([27e3b45](https://github.com/vuejs/vue-jsx-vapor/commit/27e3b45ff297cc71803729b88953a31ed47578da))
- **macros:** direct TSNonNullExpression checks ([c6b2200](https://github.com/vuejs/vue-jsx-vapor/commit/c6b2200e4cadfd500e681d6a185aae4a06ee94c5))
- **runtime/vapor:** make NodeChild generic ([f74e3b5](https://github.com/vuejs/vue-jsx-vapor/commit/f74e3b59468ce4c76102987a8be36b2b1a392162))
- **runtime/vdom:** remove _c flag for normalizeSlot ([61d5bb6](https://github.com/vuejs/vue-jsx-vapor/commit/61d5bb634d50377c7ebd76a2af3aa0ce0c8e5f93))

### Features

- **compiler/vdom:** add optimize option and replace optimizeSlots ([e598555](https://github.com/vuejs/vue-jsx-vapor/commit/e598555ddfe17190d44544b6a3812ab113822ea9))
- **runtime:** support `v-slots` types in `defineComponent` and ([1e7f259](https://github.com/vuejs/vue-jsx-vapor/commit/1e7f259aeb1595cf49660cd263040da8a8a46b63))

## [3.2.8](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.7...v3.2.8) (2026-03-30)

### Bug Fixes

- **compiler/vdom:** remove withCtx for normalizeSlot ([b1568de](https://github.com/vuejs/vue-jsx-vapor/commit/b1568ded2982b4ea32d2804d3bd47f127e6d46c8))

## [3.2.7](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.6...v3.2.7) (2026-03-29)

### Bug Fixes

- **compiler/vdom:** mark element as block if prop has jsx ([406ec74](https://github.com/vuejs/vue-jsx-vapor/commit/406ec740c74d78fa8bf940205716e89001d2671e))
- **compiler/vdom:** prevent optimize in for statement ([7d456fa](https://github.com/vuejs/vue-jsx-vapor/commit/7d456faac339650566ab04969223f0710b8fba30))
- **runtime/vdom:** invalidate detached v-for memo vnodes after unmount ([3bc38eb](https://github.com/vuejs/vue-jsx-vapor/commit/3bc38eb25624867f9c1fe07702c31a5cccdf5d6d))

### Features

- **compiler/vdom:** optimize object-expression slots ([98dcb89](https://github.com/vuejs/vue-jsx-vapor/commit/98dcb89f502791691fa736d5ec21a664112d7427))
- **vapor:** preserve static keys ([d1dca8a](https://github.com/vuejs/vue-jsx-vapor/commit/d1dca8af746c54f134c3be4c7a6e6b1d5d59cd0f))

## [3.2.6](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.5...v3.2.6) (2026-03-25)

### Bug Fixes

- **compiler/vapor:** avoid delegating same-event handlers when sibling ([b9dce34](https://github.com/vuejs/vue-jsx-vapor/commit/b9dce34f4b66313caad5f9b7335229c6a7f1637e))
- **compiler/vapor:** normalize default dynamic slot names in transform ([dc47bdf](https://github.com/vuejs/vue-jsx-vapor/commit/dc47bdf41c121956eb8957acb071bdd767a3a546))
- **compiler/vdom:** collect scope identifiers for slot optimization ([d82ef13](https://github.com/vuejs/vue-jsx-vapor/commit/d82ef1360bc8446ab0d1223623e74b989fefedc9))
- **compiler/vdom:** handle Fragment block usage for conditional ([dcf7851](https://github.com/vuejs/vue-jsx-vapor/commit/dcf7851569ad12d503793de9687e954bc20b2d6f))

## [3.2.5](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.4...v3.2.5) (2026-03-22)

### Bug Fixes

- **compiler/vapor:** add block_shape for v-if IR ([8a18c2d](https://github.com/vuejs/vue-jsx-vapor/commit/8a18c2deeb8d1b173c5b2f51b5a0a5f4228563c0))
- **compiler/vdom:** collect scope identifiers for slots flag detection ([7ae5cb6](https://github.com/vuejs/vue-jsx-vapor/commit/7ae5cb62ebf952895479a73f38dbc4a425537cc2))
- **compiler/vdom:** mark Fragment stable only when used as a block ([4d66cad](https://github.com/vuejs/vue-jsx-vapor/commit/4d66cade9af8780ad24dde6e861864f4d022cd94))

## [3.2.4](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.3...v3.2.4) (2026-03-16)

### Bug Fixes

- **compiler/vdom:** mark Provider components as dynamic slots ([72ac0cb](https://github.com/vuejs/vue-jsx-vapor/commit/72ac0cbad4b02dff720a037e021bb0126c0f7292))
- **runtime/vdom:** set PatchFlags.BAIL for normalizeVNode ([c72d5d8](https://github.com/vuejs/vue-jsx-vapor/commit/c72d5d8692d33cda0f65bfb9db367f98bb7c20b2))

### Features

- **compiler/vdom:** compile slots.xx component as a slot ([6cde1ee](https://github.com/vuejs/vue-jsx-vapor/commit/6cde1ee90ac4785c51f6f58bd1ebb816050a6eba))

### Reverts

- **compiler/vdom:** add optimizeSlots option ([8bceb59](https://github.com/vuejs/vue-jsx-vapor/commit/8bceb59e8379b7af1d6edd3c9a9d7a87dfac3b42))

## [3.2.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.2...v3.2.3) (2026-03-12)

### Bug Fixes

- **compiler/vdom:** use hash_string for VDOM cache keys ([ba2dc81](https://github.com/vuejs/vue-jsx-vapor/commit/ba2dc817f5ae415ef456fd9b937d08797808d097))
- **compiler:** treat valueless attributes as boolean true ([fc3d292](https://github.com/vuejs/vue-jsx-vapor/commit/fc3d2923751f651a2d8c3257392fab74e8df2711))
- **macros:** close inheritAttrs if only a rest prop ([1661760](https://github.com/vuejs/vue-jsx-vapor/commit/1661760ed0aab1d36b4f6603a3c0f9b414afdb94))
- **runtime:** use a computed Proxy to merge props and attrs ([b63c312](https://github.com/vuejs/vue-jsx-vapor/commit/b63c312fbccc442d35231e0e69a2b688edd0e36a))
- **types:** allow JSX elements to be arrays ([0564d64](https://github.com/vuejs/vue-jsx-vapor/commit/0564d6439b35c8e9d0d884cf90ac518dcf587229)), closes [#54](https://github.com/vuejs/vue-jsx-vapor/issues/54)

## [3.2.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.1...v3.2.2) (2026-03-08)

### Bug Fixes

- **compiler/vdom:** prevent cache this-expression ([932a6ae](https://github.com/vuejs/vue-jsx-vapor/commit/932a6ae6cec0a620735dfdbf9b5dff5aa4e0e70d))
- **compiler/vdom:** prevent hoisted this-expression ([470e6b8](https://github.com/vuejs/vue-jsx-vapor/commit/470e6b842ed3cf1a05f20323a48216e4bde40daa))
- **compiler/vdom:** transform JSX in expression with assignment targets ([7c24536](https://github.com/vuejs/vue-jsx-vapor/commit/7c2453646de39ee855ebf11992d4a805e1682662))
- **macros:** remove import shim ([14d4c6d](https://github.com/vuejs/vue-jsx-vapor/commit/14d4c6ddb4208bc628ceace504e7c9687351cfab)), closes [#53](https://github.com/vuejs/vue-jsx-vapor/issues/53)

## [3.2.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.2.0...v3.2.1) (2026-03-01)

### Bug Fixes

- **compiler/vdom:** don't convert plain text to `normalizeNode` when an ([2b6b74d](https://github.com/vuejs/vue-jsx-vapor/commit/2b6b74d61f4197ee9e65912d744c09b2ebf41fcf)), closes [#51](https://github.com/vuejs/vue-jsx-vapor/issues/51)
- **compiler/vdom:** only optimize JSX in functional scope ([6f0ac81](https://github.com/vuejs/vue-jsx-vapor/commit/6f0ac818a5cc7d52961ef8670274cbe0f23870e3))
- **compiler/vdom:** slot element and condition expression co-usage ([2b45f51](https://github.com/vuejs/vue-jsx-vapor/commit/2b45f51ced99be76ed8aa1795e50510a25068806))
- **compiler/vdom:** use createElementBlock instead of createBlock for ([aebec9a](https://github.com/vuejs/vue-jsx-vapor/commit/aebec9a400670b8031df113e26bfcb227005fd85))
- **compiler:** ignore codegen text as plain child ([9341fcd](https://github.com/vuejs/vue-jsx-vapor/commit/9341fcdd7bb957eddc6a80b5d0fceaa4555c97fb))
- **compiler:** preserve &nbsp; when trimming text ([fedff20](https://github.com/vuejs/vue-jsx-vapor/commit/fedff201d895001de90e1c05b9c9f8e2be1d793b))
- **compiler:** resolve dynamic prop names starting with underscores ([2149e83](https://github.com/vuejs/vue-jsx-vapor/commit/2149e835a7068ceb8293780562d160bc0437eeed))
- **macros/volar:** collect scopes to detect slot element's scope ([6c73397](https://github.com/vuejs/vue-jsx-vapor/commit/6c7339790e81fcb48a3b8812383249c47baa6513)), closes [#52](https://github.com/vuejs/vue-jsx-vapor/issues/52)
- **runtime/vdom:** wrap array items in normalizeVNode ([966ffc4](https://github.com/vuejs/vue-jsx-vapor/commit/966ffc44e4630c1fe08b1164e5f4c7356a9e21af))

# [3.2.0](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.23...v3.2.0) (2026-02-26)

### Bug Fixes

- **compiler:** ignore filename query for source_type ([9a8725c](https://github.com/vuejs/vue-jsx-vapor/commit/9a8725cdb0dd6948684dc7686a46dbdbaaa28e32)), closes [#50](https://github.com/vuejs/vue-jsx-vapor/issues/50)
- **compiler:** visit simple assignment target ([5bba443](https://github.com/vuejs/vue-jsx-vapor/commit/5bba4431f6923b19cb0e34ee299955b880cdb4d6))

### Features

- **runtime:** support HyperScript ([24c1b2e](https://github.com/vuejs/vue-jsx-vapor/commit/24c1b2ece05c2030ae46ba8a161f5caadd0a4406))

## [3.1.23](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.22...v3.1.23) (2026-02-19)

### Bug Fixes

- **compiler/vapor:** skip empty expressions when detecting ([5f0b847](https://github.com/vuejs/vue-jsx-vapor/commit/5f0b847d1f1ec5bb1451595b7173a75f1928085e))
- **compiler:** ensure static directive is a string ([190511f](https://github.com/vuejs/vue-jsx-vapor/commit/190511fa3e0115918ab4a6e4639143969bd1c781))
- **compiler:** introduce oxc_semantic to determine whether components ([06f2bc1](https://github.com/vuejs/vue-jsx-vapor/commit/06f2bc1232b3725926e97d3ba48837ad60a23ad6)), closes [#38](https://github.com/vuejs/vue-jsx-vapor/issues/38)

### Performance Improvements

- **compiler:** use fast-path matching for is_jsx_component ([4eb14ce](https://github.com/vuejs/vue-jsx-vapor/commit/4eb14cebcb0dc4d81884921036fadf96daec9b93))

## [3.1.22](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.21...v3.1.22) (2026-02-13)

### Bug Fixes

- **compiler/vapor:** prevent generate template when fragment has ([997d963](https://github.com/vuejs/vue-jsx-vapor/commit/997d9630ee850915a9cc8c09aaa7e8d2104bd1ec))
- **compiler:** remove unused defineVaporComponent for SSR ([9639575](https://github.com/vuejs/vue-jsx-vapor/commit/963957534f49b3c1c3e1e6434bb5b1e33616395b))
- **hmr:** use reload instead of rerender for functional component ([d3f65fb](https://github.com/vuejs/vue-jsx-vapor/commit/d3f65fb4befca08f30c89e02e56f93f36684e2ef))
- **macros/volar:** unwrapRef for exposed ([60b6c63](https://github.com/vuejs/vue-jsx-vapor/commit/60b6c6396300f309450689805a9b79dfbf9c621c))
- **macros/volar:** use defineVaporComponent instead of functional component ([33bf5ce](https://github.com/vuejs/vue-jsx-vapor/commit/33bf5ce931ba2b7fc9cbd4982d98b9f4559a30a1))

## [3.1.21](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.20...v3.1.21) (2026-02-11)

### Bug Fixes

- **compiler/vapor:** always set index for if IR ([eef760d](https://github.com/vuejs/vue-jsx-vapor/commit/eef760de21af736c05c3e68348aeb7bd9c1a2f0e))
- **compiler/vapor:** skip static key ([505db7e](https://github.com/vuejs/vue-jsx-vapor/commit/505db7e3d2b1231e6f39e3f421bedbd343c95cd4))
- **compiler:** ensure JSX is compiled to Vapor in defineVaporComponent ([148746b](https://github.com/vuejs/vue-jsx-vapor/commit/148746b4f257e7248d72f1134613ecd30bcc0db1))
- **runtime:** set __proxyed for createProxyComponent directly ([e6de6aa](https://github.com/vuejs/vue-jsx-vapor/commit/e6de6aa4da01afe76b3fd1d0f6e431506ad7e3ae))

## [3.1.20](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.19...v3.1.20) (2026-02-03)

### Bug Fixes

- **compiler/vapor:** handle invalid table nesting with dynamic child ([712ec26](https://github.com/vuejs/vue-jsx-vapor/commit/712ec26e030218cbdc680a60788deebb8b3c53dc))
- **compiler:** use createNodes instead of setNodes for fragment ([37be7f2](https://github.com/vuejs/vue-jsx-vapor/commit/37be7f247ae665144d1751d3765aaeed102377dd))
- use regex instead of string for filterId ([fac1483](https://github.com/vuejs/vue-jsx-vapor/commit/fac1483ae372eaa45b4ae8acfc6ae56e8b658a1f))

### Features

- **compiler/vapor:** support nested fragments ([38d2925](https://github.com/vuejs/vue-jsx-vapor/commit/38d29252a42f40f5ba70d06ef06e517ef0b022ab))

## [3.1.19](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.18...v3.1.19) (2026-02-01)

### Bug Fixes

- **compiler/vapor:** add key for transition if-branches ([f711dc6](https://github.com/vuejs/vue-jsx-vapor/commit/f711dc64a102cb43e5592d107800ed10b89b7170))
- **compiler/vapor:** do not escape quotes in root-level text nodes ([d843400](https://github.com/vuejs/vue-jsx-vapor/commit/d8434007b043b0b541d3e149a93c0b5244dceb47))
- **compiler/vapor:** enhance v-slot prop destructuring support ([5c7ef06](https://github.com/vuejs/vue-jsx-vapor/commit/5c7ef0652ca0aaf29489b531db2e4ce29a4fe2af))
- **compiler/vapor:** merge component v-model onUpdate handlers ([01ed414](https://github.com/vuejs/vue-jsx-vapor/commit/01ed414171ac4ca338e05c093c58c42ed2efd7f9))
- **compiler/vapor:** prevent event handler execution during emits lookup ([946fa2f](https://github.com/vuejs/vue-jsx-vapor/commit/946fa2fd5e5a2819e6365592d2ce6604b894ba43))
- **compiler/vapor:** support v-if and v-for on the same <template> ([33d97ef](https://github.com/vuejs/vue-jsx-vapor/commit/33d97ef9aa874ebce359b372f2d6346d0418e3fd))
- **compiler/vapor:** wrap handler values in functions for dynamic v-on ([514a200](https://github.com/vuejs/vue-jsx-vapor/commit/514a200e937fc040e21befcf8dd20513d8976ac6))
- use regex instead of string for filter.id ([f54d685](https://github.com/vuejs/vue-jsx-vapor/commit/f54d6852570b4406eb9ddf2bfa0e2ff31c5dbaca))

## [3.1.18](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.17...v3.1.18) (2026-01-29)

### Bug Fixes

- **compiler/vapor:** more accurate fallthrough attr support ([4c571ef](https://github.com/vuejs/vue-jsx-vapor/commit/4c571eff62574629c493813e73040013fd1a5349))
- **compiler/vapor:** only apply v-on key modifiers to keyboard events ([1bb06d8](https://github.com/vuejs/vue-jsx-vapor/commit/1bb06d8d1dc954f538200a664a63b40f666ba83e))
- **compiler/vapor:** prevent nested components from inheriting parent ([f5539ec](https://github.com/vuejs/vue-jsx-vapor/commit/f5539ec85bab110fc90073f8de8848a71c063cd1))
- **volar/jsx-element:** refine type inference ([dc21389](https://github.com/vuejs/vue-jsx-vapor/commit/dc21389ecd0dedb29e7e37c0983d8cc238c5d44f))

### Features

- **compiler/vapor:** support merging multiple event handlers on ([4471831](https://github.com/vuejs/vue-jsx-vapor/commit/447183183fbb2ab523928974a1a5a868c7672f63))
- **macros/volar:** support auto infer slot types for defineComponent ([1f7f474](https://github.com/vuejs/vue-jsx-vapor/commit/1f7f4741f00db342c13e772b5f82b1c12d643107))

## [3.1.17](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.16...v3.1.17) (2026-01-28)

### Bug Fixes

- **compiler/vdom:** merge v-model and onUpdate handlers ([501dfb6](https://github.com/vuejs/vue-jsx-vapor/commit/501dfb64a2cc49c963cb83b7109618b1cf564965)), closes [#43](https://github.com/vuejs/vue-jsx-vapor/issues/43)
- **macros:** use proxy slots to keep reactivity ([e834f13](https://github.com/vuejs/vue-jsx-vapor/commit/e834f13af78a7b789db2027061536f61ad7a37c1))
- **runtime:** remove **NO_SIDE_EFFECTS** flag ([41d6e8d](https://github.com/vuejs/vue-jsx-vapor/commit/41d6e8d9cc686b87da3993fcbc49807fc5dc8823))

### Features

- **macros/volar:** support auto infer slot type ([c1325cd](https://github.com/vuejs/vue-jsx-vapor/commit/c1325cdd2c87f5f269b0c29ee2588f277b82d50a))

## [3.1.16](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.15...v3.1.16) (2026-01-27)

### Bug Fixes

- **compiler/vdom:** prevent generate redundant normalizeVNode when with ([f83bf65](https://github.com/vuejs/vue-jsx-vapor/commit/f83bf65da63bc45a626115ad257149bb732768d9)), closes [#42](https://github.com/vuejs/vue-jsx-vapor/issues/42)
- **compiler:** prevent mark _temp as static for LogicalExpression ([f5ef8f5](https://github.com/vuejs/vue-jsx-vapor/commit/f5ef8f5c30c3518df49e9bbb4ba534539ea0ccc4)), closes [#41](https://github.com/vuejs/vue-jsx-vapor/issues/41)

### Features

- **compiler/vapor:** add withVaporCtx helper to manage currentInstance ([47929f9](https://github.com/vuejs/vue-jsx-vapor/commit/47929f9ec95f3fcd8782b85b1544f190c44376e3))
- **compiler/vapor:** support defineVaporCustomElement ([420c903](https://github.com/vuejs/vue-jsx-vapor/commit/420c9036a6d0470b9391b039d403c0c1e318a933))
- **compiler/vapor:** support slot ([1e0767b](https://github.com/vuejs/vue-jsx-vapor/commit/1e0767b84ff5e69f930003e3d921e9af0d523deb))
- **compiler/vdom:** support slot ([9b3d7e8](https://github.com/vuejs/vue-jsx-vapor/commit/9b3d7e85a9c53658815b15076b6bf7a7613284bc))
- support custom-element ([82dd87f](https://github.com/vuejs/vue-jsx-vapor/commit/82dd87f195121c636728b7b783a1c2831596980a))

## [3.1.15](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.14...v3.1.15) (2026-01-24)

### Bug Fixes

- **runtime:** expose SSR ([9c8ff33](https://github.com/vuejs/vue-jsx-vapor/commit/9c8ff33412738c165e72f45bf69d81a15e7110e7))

### Features

- **compiler/vapor:** support svg and MathML ([98f47f4](https://github.com/vuejs/vue-jsx-vapor/commit/98f47f4ac93d8fec5439d1d17d74f2deaac39e10))

## [3.1.14](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.13...v3.1.14) (2026-01-23)

### Bug Fixes

- **compiler/vdom:** prevent mark condition expression as static ([a6c0cb5](https://github.com/vuejs/vue-jsx-vapor/commit/a6c0cb53481089f53b421134cb8d6bff427d83db))

### Features

- **compiler:** support custom runtimeModuleName ([fa772d1](https://github.com/vuejs/vue-jsx-vapor/commit/fa772d1fa2aee6fd39ee2bab23255cf02847a2f6))
- support bun plugin ([00aa94b](https://github.com/vuejs/vue-jsx-vapor/commit/00aa94b69c19611926d0b669d79be6d8af6bc075))

## [3.1.13](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.12...v3.1.13) (2026-01-22)

### Bug Fixes

- **compiler/vapor:** remove empty_text child ([bf87609](https://github.com/vuejs/vue-jsx-vapor/commit/bf8760972b3cf550a27560b6fbea741927835d46))
- **compiler:** preserve non-breaking spaces in JSX ([c104e6a](https://github.com/vuejs/vue-jsx-vapor/commit/c104e6afe44f10f9539201cd911d35bc5fa9b00a))
- **compiler:** regist ssr moduels for defineVaporSSRComponent ([f4d25a7](https://github.com/vuejs/vue-jsx-vapor/commit/f4d25a79ce4c771e41bfffb9b55814634e123b41))

### Features

- **compiler/vapor:** hydration ([e3722c6](https://github.com/vuejs/vue-jsx-vapor/commit/e3722c675ad26046ede23859dfb555e49990db9b))
- **compiler/vapor:** v-html and v-text work with component ([24d8cd8](https://github.com/vuejs/vue-jsx-vapor/commit/24d8cd8595519739d6c18d173921928df74422e7))
- support hydration ([3f235d9](https://github.com/vuejs/vue-jsx-vapor/commit/3f235d9d3d5cc5caaeccc907230539e749d2ff1e))

## [3.1.12](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.10...v3.1.12) (2026-01-15)

### Bug Fixes

- **compiler:** escape HTML chars ([9a9ae27](https://github.com/vuejs/vue-jsx-vapor/commit/9a9ae272f3746d97edcda58843b5b1d765ba58c2))
- **compiler:** prevent process JSXEmptyExpression for props ([e67b463](https://github.com/vuejs/vue-jsx-vapor/commit/e67b463a585da05546adfc890575763c09b55435))
- **compiler:** prevent process value prop as directive ([cc9c31a](https://github.com/vuejs/vue-jsx-vapor/commit/cc9c31a884879740068eb8b6a0413c43f95085a2))
- **compiler:** wrapping resolveDirective for custom directive ([e1a37b8](https://github.com/vuejs/vue-jsx-vapor/commit/e1a37b858cfd4095d8362b2e2677c467830bcdad))

### Features

- **compiler:** support Transition and TransitionGroup ([13bd49b](https://github.com/vuejs/vue-jsx-vapor/commit/13bd49b95be437711252fed6ea8a185a6a2617f9))
- **hmr:** support defineComponentName option ([1664b82](https://github.com/vuejs/vue-jsx-vapor/commit/1664b82289e353c32c767f0d683ed1103c003777)), closes [#35](https://github.com/vuejs/vue-jsx-vapor/issues/35)
- **vapor:** support key ([89b502d](https://github.com/vuejs/vue-jsx-vapor/commit/89b502dbc3e5c02e0b1a87cb0c5f6e898d087f29))

### Performance Improvements

- **compiler:** remove IIFE that only returns an expression ([ac72506](https://github.com/vuejs/vue-jsx-vapor/commit/ac725066c6ab4bfb4f13f485da0df86367d8cea7))
- **compiler:** use oxc_ast_visit instead of oxc_traverse ([32b789e](https://github.com/vuejs/vue-jsx-vapor/commit/32b789eb15fbc3560598e0a2070b7227e4817f98))
- **macros:** add code filter hooks ([fe8d82f](https://github.com/vuejs/vue-jsx-vapor/commit/fe8d82f83b90e9774f10298b345471cac405d8c9))
- **vapor:** use Direcives struct instead of find_prop ([ede1ab3](https://github.com/vuejs/vue-jsx-vapor/commit/ede1ab3ce2bc40bf55de3dfd25647f6937f72229))

## [3.1.11](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.10...v3.1.11) (2026-01-11)

### Features

- **hmr:** support defineComponentName option ([1664b82](https://github.com/vuejs/vue-jsx-vapor/commit/1664b82289e353c32c767f0d683ed1103c003777)), closes [#35](https://github.com/vuejs/vue-jsx-vapor/issues/35)

### Performance Improvements

- **compiler:** remove IIFE that only returns an expression ([ac72506](https://github.com/vuejs/vue-jsx-vapor/commit/ac725066c6ab4bfb4f13f485da0df86367d8cea7))
- **compiler:** use oxc_ast_visit instead of oxc_traverse ([32b789e](https://github.com/vuejs/vue-jsx-vapor/commit/32b789eb15fbc3560598e0a2070b7227e4817f98))
- **macros:** add code filter hooks ([fe8d82f](https://github.com/vuejs/vue-jsx-vapor/commit/fe8d82f83b90e9774f10298b345471cac405d8c9))
- **vapor:** use Direcives struct instead of find_prop ([ede1ab3](https://github.com/vuejs/vue-jsx-vapor/commit/ede1ab3ce2bc40bf55de3dfd25647f6937f72229))

## [3.1.10](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.9...v3.1.10) (2026-01-06)

### Features

- **vue-jsx-vapor:** use virtual helper modules to prevent deps on ([654da93](https://github.com/vuejs/vue-jsx-vapor/commit/654da93778c30727f313c691f76ad66965c1d37e))

## [3.1.9](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.8...v3.1.9) (2026-01-02)

## [3.1.8](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.7...v3.1.8) (2026-01-02)

### Bug Fixes

- **compiler/dom:** slots in v-for should be dynamic ([d6fd49e](https://github.com/vuejs/vue-jsx-vapor/commit/d6fd49eb7b4105d1f581b253f785939f8840aedf))

## [3.1.7](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.6...v3.1.7) (2025-12-31)

## [3.1.6](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.5...v3.1.6) (2025-12-31)

### Bug Fixes

- **compiler/vdom:** prevent cache include slot props's events for ([0ce3a55](https://github.com/vuejs/vue-jsx-vapor/commit/0ce3a55f3ca14b689c02ceded9d4c056a6e60068)), closes [#30](https://github.com/vuejs/vue-jsx-vapor/issues/30)
- **compiler:** add missing _temp variable ([2b4b691](https://github.com/vuejs/vue-jsx-vapor/commit/2b4b6916594a9d1b1e0be7a993071a56e443f8c7)), closes [#31](https://github.com/vuejs/vue-jsx-vapor/issues/31)
- **compiler:** remove unused withCtx helper for Fragment ([afdec4a](https://github.com/vuejs/vue-jsx-vapor/commit/afdec4a4000a40e0c1493c12085ab19cb820ebdb))

## [3.1.5](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.4...v3.1.5) (2025-12-30)

### Bug Fixes

- **compiler:** use cache for LogicalExpression ([f3e14b3](https://github.com/vuejs/vue-jsx-vapor/commit/f3e14b32b6f56f3c1cae7f49f60969e8e3bf3316))
- **runtime:** use Text instead of Comment to support undefined ref ([e0e5a4d](https://github.com/vuejs/vue-jsx-vapor/commit/e0e5a4d5cde58f76df36131a6c88f9057b05ae4b))

### Features

- **compiler:** convert ObjectExpression and FunctionExpression to ([38e6057](https://github.com/vuejs/vue-jsx-vapor/commit/38e60575606ddf65d152521a02c8c2277e3b4246)), closes [#29](https://github.com/vuejs/vue-jsx-vapor/issues/29)
- **compiler:** support LogicalExpression with coalesce ([0f48e4c](https://github.com/vuejs/vue-jsx-vapor/commit/0f48e4c625905c0ebc896b254e7ebf66481d3183))

## [3.1.4](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.3...v3.1.4) (2025-12-29)

### Bug Fixes

- **runtime:** prevent render undefined ([7b8c058](https://github.com/vuejs/vue-jsx-vapor/commit/7b8c0582a5e481cc542cb8fc7f75ce35d5bdf3e6)), closes [#27](https://github.com/vuejs/vue-jsx-vapor/issues/27)

### Features

- **hmr:** support rerender render function ([4c394e5](https://github.com/vuejs/vue-jsx-vapor/commit/4c394e5fd6751192fc46f461387d6c5b9703c3a5)), closes [#28](https://github.com/vuejs/vue-jsx-vapor/issues/28)
- **vue-jsx-vapor:** add compiler options ([1bb3932](https://github.com/vuejs/vue-jsx-vapor/commit/1bb393268f318303155a4e418d2372ab84e64d33))

### Performance Improvements

- **compiler/vdom:** use take_in instead of clone_in for JSXExpression ([76c53bd](https://github.com/vuejs/vue-jsx-vapor/commit/76c53bd23d51a67b877960b49284f1b4f9e38dad))
- **compiler:** remove empty_text ([c796b83](https://github.com/vuejs/vue-jsx-vapor/commit/c796b837cd9a31af0afa87e190ba789fc8b1536d))

## [3.1.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.2...v3.1.3) (2025-12-26)

### Bug Fixes

- add index for createVNodeCache ([0c9af89](https://github.com/vuejs/vue-jsx-vapor/commit/0c9af89949516a1e018d85daccbafd99179d9b1e))

### Features

- **compiler/vdom:** check key for v-memo in v-for ([6f7f1a3](https://github.com/vuejs/vue-jsx-vapor/commit/6f7f1a3c5d5fbbdfde2988ffdf4dfe5e7ec133a5))
- **compiler/vdom:** support map expression ([ab16f06](https://github.com/vuejs/vue-jsx-vapor/commit/ab16f06e577bceced0031ac4eba176a71a42e4d5))

### Performance Improvements

- **compiler:** use createElementBlock instead of createBlock for v-for ([7a86c07](https://github.com/vuejs/vue-jsx-vapor/commit/7a86c072571ed84ace5f022369e76894c013433a))

## [3.1.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.1...v3.1.2) (2025-12-26)

### Bug Fixes

- **compiler:** prevent v-for error in browser ([1cf005b](https://github.com/vuejs/vue-jsx-vapor/commit/1cf005ba1fdeeb17a2b6e27e431a137e2e336113))

## [3.1.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.1.0...v3.1.1) (2025-12-25)

### Bug Fixes

- **compiler/vdom:** prevent JSXText.raw unwrap error in browser ([85699ae](https://github.com/vuejs/vue-jsx-vapor/commit/85699ae0f3f87587ab9989c4b3b4d6e8635c1166))

# [3.1.0](https://github.com/vuejs/vue-jsx-vapor/compare/v3.0.4...v3.1.0) (2025-12-25)

### Features

- **compiler:** support generating Virtual DOM ([#26](https://github.com/vuejs/vue-jsx-vapor/issues/26)) ([c1701db](https://github.com/vuejs/vue-jsx-vapor/commit/c1701dbd691c95db37cb83fd39bbd75aec8730e1))

## [3.0.4](https://github.com/vuejs/vue-jsx-vapor/compare/v3.0.3...v3.0.4) (2025-12-10)

### Features

- normalize setup-fn result ([8fa28ad](https://github.com/vuejs/vue-jsx-vapor/commit/8fa28add84e4d47dd68e1ebe9eac7fb2ec832d4a))

## [3.0.3](https://github.com/vuejs/vue-jsx-vapor/compare/v3.0.2...v3.0.3) (2025-12-10)

### Bug Fixes

- **runtime:** prevent proxy setup fn multiple ([84cd14b](https://github.com/vuejs/vue-jsx-vapor/commit/84cd14bd1419c2a3f8839866e51fdbd0704e8acb)), closes [#24](https://github.com/vuejs/vue-jsx-vapor/issues/24)

## [3.0.2](https://github.com/vuejs/vue-jsx-vapor/compare/v3.0.1...v3.0.2) (2025-12-09)

### Bug Fixes

- **macros:** sync localValue with prop changes for defineModel ([95d2d89](https://github.com/vuejs/vue-jsx-vapor/commit/95d2d89e8410fb246f2da98e53f72e37f4b0fdea))

## [3.0.1](https://github.com/vuejs/vue-jsx-vapor/compare/v3.0.0...v3.0.1) (2025-12-03)

### Bug Fixes

- **compiler-rs:** prevent compiler functional component to vapor when ([2e30262](https://github.com/vuejs/vue-jsx-vapor/commit/2e302628c301aa3706e25737cf6470e1b61becff))

# [3.0.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.7.4...v3.0.0) (2025-11-29)

## [2.7.4](https://github.com/vuejs/vue-jsx-vapor/compare/v2.7.3...v2.7.4) (2025-11-29)

### Bug Fixes

- **compiler-rs:** move context.slots to block.slots for nested slots ([717a6ac](https://github.com/vuejs/vue-jsx-vapor/commit/717a6ace4c078a2e134bc62ba01f496fee03f695))
- **vue-jsx-vapor:** move macros before compiler-rs ([7332859](https://github.com/vuejs/vue-jsx-vapor/commit/7332859fd69c05d4a80d50527465cfbc2dfb2d33))

## [2.7.3](https://github.com/vuejs/vue-jsx-vapor/compare/v2.7.2...v2.7.3) (2025-11-28)

## [2.7.2](https://github.com/vuejs/vue-jsx-vapor/compare/v2.7.1...v2.7.2) (2025-11-28)

## [2.7.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.7.0...v2.7.1) (2025-11-28)

# [2.7.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.8...v2.7.0) (2025-11-28)

### Bug Fixes

- **compiler:** prevent transforming v-slot with non-ObjectExpression ([73be347](https://github.com/vuejs/vue-jsx-vapor/commit/73be34759e7e9b05b84a6eadcb3f6faf080b827d))

## [2.6.8](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.7...v2.6.8) (2025-10-22)

### Bug Fixes

- **macros:** return VNode for generic defineComponent ([3bd71f8](https://github.com/vuejs/vue-jsx-vapor/commit/3bd71f8d5e69c7e6353fc570ffeee2ed6e5a6b8a)), closes [#21](https://github.com/vuejs/vue-jsx-vapor/issues/21)

## [2.6.7](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.6...v2.6.7) (2025-09-30)

### Bug Fixes

- **compiler:** escape html for safer template output ([d02e238](https://github.com/vuejs/vue-jsx-vapor/commit/d02e238ca77788d0b616ab60365d55609ca3aa5c))
- **compiler:** treat template v-for with single component child as component ([f657781](https://github.com/vuejs/vue-jsx-vapor/commit/f657781117713914adce7156d272b80132afb382))

## [2.6.6](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.4...v2.6.6) (2025-09-23)

### Bug Fixes

- **macros:** add placeholder after removed params ([e7b81c1](https://github.com/vuejs/vue-jsx-vapor/commit/e7b81c12d0c5a62225bc79921f4571f001b75daa))
- **macros:** prevent handle dts files ([a34b23c](https://github.com/vuejs/vue-jsx-vapor/commit/a34b23c589e28a151236715255ecda7f2268857c))
- **runtime:** correct expose types for VaporComponentInstance ([ebe60a6](https://github.com/vuejs/vue-jsx-vapor/commit/ebe60a690a4a45cc1d7dc017e7a750dc29c604c1))
- **runtime:** handle undefined default slot for Fragment ([8a349d1](https://github.com/vuejs/vue-jsx-vapor/commit/8a349d173b7969e16b41a96c257a014b34c57f11))

### Features

- **macros:** add "/" prefix for helper-id ([341d18c](https://github.com/vuejs/vue-jsx-vapor/commit/341d18c35c442ffa5e962dd088a99f7b63705bdd))
- **macros:** support generic components ([ff75eb7](https://github.com/vuejs/vue-jsx-vapor/commit/ff75eb794b3352734498fbb32e3a943beab9fb1c))

## [2.6.4](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.3...v2.6.4) (2025-09-06)

### Bug Fixes

- **volar/jsx-element:** return VaporInstance for functional component ([3b14249](https://github.com/vuejs/vue-jsx-vapor/commit/3b142496a05993f85d1f41a8824a4ab22affa0fd))

## [2.6.3](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.2...v2.6.3) (2025-09-06)

### Bug Fixes

- **compiler:** adjust children generation order for hydration ([128eb21](https://github.com/vuejs/vue-jsx-vapor/commit/128eb213879dc5279d36edc79f74d578c3b3d31c))

### Features

- **volar:** introduce jsx-element ([264c7be](https://github.com/vuejs/vue-jsx-vapor/commit/264c7be9cf98d11d70d3015f20bc86b31fe3aca6))

## [2.6.2](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.1...v2.6.2) (2025-08-08)

### Bug Fixes

- **babel:** import createComponentWithFallback from vue-jsx-vapor ([0c5b966](https://github.com/vuejs/vue-jsx-vapor/commit/0c5b96608e61a13fdf8f9d9e14df5bca8ffc7a1e))
- **runtime:** correct props type for h ([443945b](https://github.com/vuejs/vue-jsx-vapor/commit/443945bbc01446fcdd025385aa05880d59441052))
- **runtime:** normalizeNode slots for createComponentWithFallback ([2f8e6fc](https://github.com/vuejs/vue-jsx-vapor/commit/2f8e6fcfca11cce4b098eac15a083beebd37674d))

### Features

- **compiler:** add withFallback option to compile components to createComponentWithFallback ([0c2d470](https://github.com/vuejs/vue-jsx-vapor/commit/0c2d4703e88028867846b50cbcccc1763d982c82))
- **macros:** add verification feature for return keyword ([65c6a5e](https://github.com/vuejs/vue-jsx-vapor/commit/65c6a5ef30b3bc56790f598a89b05cff36cb0093))

## [2.6.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.6.0...v2.6.1) (2025-08-05)

### Bug Fixes

- **macros:** correct types for defineComponent and defineVaporComponent ([8a79bdb](https://github.com/vuejs/vue-jsx-vapor/commit/8a79bdbbbe5252f325c27ee22f69bfcd4e398bc9))

# [2.6.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.5.4-beta.1...v2.6.0) (2025-07-29)

### Bug Fixes

- **macros:** allow VariableStatement for defineModel ([9769f27](https://github.com/vuejs/vue-jsx-vapor/commit/9769f271d4de2734f0e0e14a8532e24bbefe1e21))
- **macros:** prevent return defineComponent for generic component ([dc64b7f](https://github.com/vuejs/vue-jsx-vapor/commit/dc64b7f172dfdef8e4dd5ed86d6f10bd776e58e9))
- **macros:** return DefineComponent type for defineComponent ([5803b5e](https://github.com/vuejs/vue-jsx-vapor/commit/5803b5ee29500b28350bb44883cf83d21122a5c8))

### Features

- introduce @vue-jsx-vapor/runtime ([27add9e](https://github.com/vuejs/vue-jsx-vapor/commit/27add9e4938c854a337598adae37ecfa0caa1ccb))
- **vue-jsx-vapor:** support functional props for h ([4fb5d61](https://github.com/vuejs/vue-jsx-vapor/commit/4fb5d616d4fd6f143c6482b22e1267211d3892f1))

## [2.5.4-beta.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.5.3...v2.5.4-beta.1) (2025-07-23)

## [2.5.3](https://github.com/vuejs/vue-jsx-vapor/compare/v2.5.2...v2.5.3) (2025-07-22)

### Features

- **compiler:** add fast-remove flag ([4e549e1](https://github.com/vuejs/vue-jsx-vapor/commit/4e549e193bd12826001a15a7c95103f0cd4f900e))
- **compiler:** support JSXComponent in JSXExpressionContainer ([c69e8ca](https://github.com/vuejs/vue-jsx-vapor/commit/c69e8ca1f879e2e37d4f43f5d0ea73b071222955))
- **eslint:** support template literal interpolation for define-style ([5be5080](https://github.com/vuejs/vue-jsx-vapor/commit/5be5080d47558c000f4d6ba39673ad93856fb2d8))
- **macros/volar:** allow define styles after the ReturnStatement ([255479b](https://github.com/vuejs/vue-jsx-vapor/commit/255479b00fc004474468fde554bbd7649066137a))
- **vue-jsx-vapor:** support h and Fragment ([c4e0bbe](https://github.com/vuejs/vue-jsx-vapor/commit/c4e0bbe114d903f2c9a8e240ed324bfd3b2bbc5a))

## [2.5.2](https://github.com/vuejs/vue-jsx-vapor/compare/v2.5.1...v2.5.2) (2025-07-17)

### Bug Fixes

- **ts-macro:** prevent useSelector undefined error ([1800b44](https://github.com/vuejs/vue-jsx-vapor/commit/1800b444bfeb3378151e1e66f842652a6c20b3e8))
- **vue-jsx-vapor:** generate correct HMR ([27179f6](https://github.com/vuejs/vue-jsx-vapor/commit/27179f6491bbcd2e64628e868a8d7090c8f07eb4))

### Features

- **macros:** support vue sfc ([0106c80](https://github.com/vuejs/vue-jsx-vapor/commit/0106c80a515851f7ec8e87d76999bc91a17ea4a7))
- **vue-jsx-vapor:** support vue sfc ([c24d3c7](https://github.com/vuejs/vue-jsx-vapor/commit/c24d3c73b6195b57c3b49ecd663ab3dfa0ae5e0a))

## [2.5.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.5.0...v2.5.1) (2025-07-13)

### Bug Fixes

- **compiler:** remove compiler error for v-slots ([033d62f](https://github.com/vuejs/vue-jsx-vapor/commit/033d62fcbc36ae2474792e6fe5f7a698495d00df))
- **compiler:** use underscores instead of colons for cached name ([0ffd1c6](https://github.com/vuejs/vue-jsx-vapor/commit/0ffd1c68339cdb1a935f91ee781b1ebabaf4c981))

### Features

- **compiler:** generate more efficient runtime code for specific interpolation patterns ([3c22e74](https://github.com/vuejs/vue-jsx-vapor/commit/3c22e749fca4a863fe3f0c004924ad972f6c00e3))
- **compiler:** support JSXNamespacedName for v-model ([941fb83](https://github.com/vuejs/vue-jsx-vapor/commit/941fb83933c8240bdaf8d8995b4a6a291b7965e9))
- **vue-jsx-vapor:** add getCurrentInstance ([067f018](https://github.com/vuejs/vue-jsx-vapor/commit/067f018817afcebb98ec6199dd1aba5ff7458609))

# [2.5.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.8...v2.5.0) (2025-07-07)

### Features

- add generator ([#9](https://github.com/vuejs/vue-jsx-vapor/issues/9)) ([88aea39](https://github.com/vuejs/vue-jsx-vapor/commit/88aea3989c8c99a6888901bfa91993736ff93683))

## [2.4.8](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.7...v2.4.8) (2025-07-05)

### Bug Fixes

- **compiler:** use parseExpression instead of walkIdentifiers ([13fa2f4](https://github.com/vuejs/vue-jsx-vapor/commit/13fa2f40e30ec3bcae2d2f438f35307e80f366de))

## [2.4.7](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.6...v2.4.7) (2025-07-04)

### Features

- support functional component in interop mode ([26afc8c](https://github.com/vuejs/vue-jsx-vapor/commit/26afc8ccf3887066feffefadd01782678f55a6a9))

## [2.4.6](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.5...v2.4.6) (2025-06-27)

### Bug Fixes

- **compiler-vapor:** properly locate last if node ([9633b9c](https://github.com/vuejs/vue-jsx-vapor/commit/9633b9cec201be95275a5f5328490dc3011bdcf7))
- **compiler:** correct execution order of operations ([485e709](https://github.com/vuejs/vue-jsx-vapor/commit/485e709e33a62ae095006ffbef7c830083ddcb85))
- **compiler:** prevent v-for components from being single root ([9c10b3b](https://github.com/vuejs/vue-jsx-vapor/commit/9c10b3b9018b2512efbbac243a2e16562ff7a32b))

### Features

- add sourceMap option ([9566477](https://github.com/vuejs/vue-jsx-vapor/commit/95664775d5750dc641bc60dfb4a52ac1832c4158))
- **vue-jsx-vapor:** add class and style for IntrinsicAttributes ([997045f](https://github.com/vuejs/vue-jsx-vapor/commit/997045feb0b77d05cec87704673d2736065c1e74))

## [2.4.5](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.4...v2.4.5) (2025-06-12)

### Features

- **eslint:** enhance offset calculation for defineStyle formatting ([7d53c74](https://github.com/vuejs/vue-jsx-vapor/commit/7d53c74642078ccadb0534322dcdb6a273503e1b))
- **macros:** improve handling of required props in defineComponent ([1889468](https://github.com/vuejs/vue-jsx-vapor/commit/1889468f68c70814e5c029b928aa0894e8a28886))

## [2.4.4](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.3...v2.4.4) (2025-06-03)

### Features

- **vue-jsx-vapor:** expose jsx-runtime/dom ([2802d74](https://github.com/vuejs/vue-jsx-vapor/commit/2802d7483965e46631b440f3d9b34f00e1eb3e10))

## [2.4.3](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.2...v2.4.3) (2025-06-01)

### Bug Fixes

- **compiler:** use createNodes instead of setNodes for v-slot ([1c5cf09](https://github.com/vuejs/vue-jsx-vapor/commit/1c5cf090c9edb9dde36309054ced58e81a58d711))

## [2.4.2](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.1...v2.4.2) (2025-05-29)

### Bug Fixes

- **comiler:** unwrap type for expressions ([a5c0c85](https://github.com/vuejs/vue-jsx-vapor/commit/a5c0c8521a0b4af0fba485214ff365b42d1f513b))
- **vue-jsx-vapor:** remove pauseTracking ([78fcc0a](https://github.com/vuejs/vue-jsx-vapor/commit/78fcc0a0b06e83539ca8baa4d2821b13d423b4b6))

### Features

- **vue-jsx-vapor:** support array expression ([bccb5ef](https://github.com/vuejs/vue-jsx-vapor/commit/bccb5ef9e7d3dd2115951c2b459694c06bd9be38))

## [2.4.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.4.0...v2.4.1) (2025-05-26)

### Bug Fixes

- **vue-jsx-vapor:** expose correct jsx-runtime type ([bdd3613](https://github.com/vuejs/vue-jsx-vapor/commit/bdd36133dc4e49efc4d1af916058ee655ddb8b83))

### Features

- **macros:** use vue-jsx-vapor/runtime to support browser environments ([20be1a0](https://github.com/vuejs/vue-jsx-vapor/commit/20be1a0ce7385ee4d1821444470f106c1e585039))

# [2.4.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.3.6...v2.4.0) (2025-05-26)

### Bug Fixes

- **babel:** add typescript plugin for parse ([2d0cd50](https://github.com/vuejs/vue-jsx-vapor/commit/2d0cd50245ac6c6add853b7c69c6a86758a0b9c4))
- **vue-jsx-vapor/volar:** correct passing macros's options ([21d8b0a](https://github.com/vuejs/vue-jsx-vapor/commit/21d8b0a390db96ad9f8a1f200715579d3dc97609))

### Features

- **macros/define-style:** support navigation for css-modules ([710127d](https://github.com/vuejs/vue-jsx-vapor/commit/710127d020fc10d2bb4a85c3cc83986fa2294440))
- **macros:** add JSX support for auto generate props ([4cfcc0d](https://github.com/vuejs/vue-jsx-vapor/commit/4cfcc0ded95f03281cf166c5ae0fdc309003e0d5))
- **macros:** props allowed to be overridden for defineComponent ([2f5ce4a](https://github.com/vuejs/vue-jsx-vapor/commit/2f5ce4ad78677c755764b9a199d70665c366baab))
- **vue-jsx-vapor:** add pauseTracking and pauseTracking for createNodes ([617eb2f](https://github.com/vuejs/vue-jsx-vapor/commit/617eb2f0c0ebb6155b11e4a1bf1b0e627f447e75))
- **vue-jsx-vapor:** introduce useProps and useFullProps ([69041a7](https://github.com/vuejs/vue-jsx-vapor/commit/69041a748f6908c9a1e1a2750107defd6a3308fb))
- **vue-jsx-vapor:** support custom HTMLAttributes for jsx-runtime ([22fb370](https://github.com/vuejs/vue-jsx-vapor/commit/22fb370ab8468268c1f7934326943c61d92f342d))

## [2.3.6](https://github.com/vuejs/vue-jsx-vapor/compare/v2.3.5...v2.3.6) (2025-05-12)

### Features

- **vue-jsx-vapor:** support vaporComponent for createNodes ([403a800](https://github.com/vuejs/vue-jsx-vapor/commit/403a800e60166bd225ebbfb9b60d4c3ee6f68dbb))

## [2.3.5](https://github.com/vuejs/vue-jsx-vapor/compare/v2.3.4...v2.3.5) (2025-05-05)

### Features

- **macros:** support :slotted for defineStyle ([fb10489](https://github.com/vuejs/vue-jsx-vapor/commit/fb10489f0674b0756ef8bbc7250b6ee545d7dc14))

## [2.3.4](https://github.com/vuejs/vue-jsx-vapor/compare/v2.3.3...v2.3.4) (2025-05-02)

### Bug Fixes

- **eslint/jsx-sort-props:** correct sort for reservedProps ([7ddd014](https://github.com/vuejs/vue-jsx-vapor/commit/7ddd01492bcb4d451683a71b8868538aa1ae1e12))
- **macros:** make alias option optional ([d459bd1](https://github.com/vuejs/vue-jsx-vapor/commit/d459bd1baf2f7fccd7830812aae30b7a680b701f))

## [2.3.3](https://github.com/vuejs/vue-jsx-vapor/compare/v2.3.2...v2.3.3) (2025-04-28)

### Features

- **compiler:** defaults prop.value to true when it is null ([e653e77](https://github.com/vuejs/vue-jsx-vapor/commit/e653e77f34202a4874eb26b82720775b0411cbfb))
- **macros:** automatically infer type from default value ([d7b31d6](https://github.com/vuejs/vue-jsx-vapor/commit/d7b31d67b70277141d427b036f4f09917c829238))
- **macros:** automatically infer type from default value for defineModel ([47c139e](https://github.com/vuejs/vue-jsx-vapor/commit/47c139e93d6cb6ee5f12e15de485ec2a2138c20b))

## [2.3.2](https://github.com/vuejs/vue-jsx-vapor/compare/v2.3.1...v2.3.2) (2025-04-26)

### Bug Fixes

- **macros/volar:** add semicolon for defineComponent ([1289cb3](https://github.com/vuejs/vue-jsx-vapor/commit/1289cb3c13d6414fba6b2804109a647a9627a2c2))

## [2.3.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.3.0...v2.3.1) (2025-04-25)

# [2.3.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.2.0...v2.3.0) (2025-04-10)

### Features

- introduce eslint ([f241afa](https://github.com/vuejs/vue-jsx-vapor/commit/f241afa302d026dc0fa6e3d76ef2a26bfac9b37d))
- **macros/defineComponent:** support auto return functional component for SSR ([c0b310f](https://github.com/vuejs/vue-jsx-vapor/commit/c0b310f36453015201ed6c8e77f8b720310d8fda))

# [2.2.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.8...v2.2.0) (2025-04-05)

### Features

- **vue-jsx-vapor:** support SSR ([1ae4fe9](https://github.com/vuejs/vue-jsx-vapor/commit/1ae4fe9ceb66a280b689675c880a7870dac13160))

## [2.1.8](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.7...v2.1.8) (2025-03-28)

### Bug Fixes

- **vue-jsx-vapor:** prevent register HMR in production environment ([cab7de4](https://github.com/vuejs/vue-jsx-vapor/commit/cab7de4f3a9582ab8cb2a4d2d563563d7d8d053f))

## [2.1.7](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.6...v2.1.7) (2025-03-25)

### Bug Fixes

- **macros/volar:** use __MACROS_ctx to infer type ([0a5b315](https://github.com/vuejs/vue-jsx-vapor/commit/0a5b31559a909dc13197ec8d538f91bbfff5238c))

### Features

- **vue-jsx-vapor:** support hmr ([c1091da](https://github.com/vuejs/vue-jsx-vapor/commit/c1091dab41240b4b4d89d11d90eea284bc9bd414))
- **vue-jsx-vapor:** support hmr for functional components ([faed7fa](https://github.com/vuejs/vue-jsx-vapor/commit/faed7fa4b72e3a52bd28e03d945d90c44a450fa5))

### Performance Improvements

- **macors/volar:** optimize infer type performance ([bebec2b](https://github.com/vuejs/vue-jsx-vapor/commit/bebec2bea59f2f24a1772cb2a83964a7524d3acc))

## [2.1.6](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.5...v2.1.6) (2025-03-20)

### Bug Fixes

- **compiler:** use modelValueModifiers instead of modelModifiers ([563b2f0](https://github.com/vuejs/vue-jsx-vapor/commit/563b2f05437f72eb6cbf6a615c5def24ce95e3a6))
- **macros:** remove lib option ([9548729](https://github.com/vuejs/vue-jsx-vapor/commit/95487294b8e1953ad07ea29f22909cebdc626cf3))

## [2.1.5](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.4...v2.1.5) (2025-03-19)

### Features

- **compiler:** support v-text directive ([98a24d6](https://github.com/vuejs/vue-jsx-vapor/commit/98a24d62b13ecf0e6266939d417ae7ff4915426b))

## [2.1.4](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.3...v2.1.4) (2025-03-18)

### Features

- **vue-jsx-vapor:** use virtual code to support browser environments ([db1660e](https://github.com/vuejs/vue-jsx-vapor/commit/db1660edf5d109c55f2bd045fed5b9d08b436be2))

## [2.1.3](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.2...v2.1.3) (2025-03-18)

### Bug Fixes

- **compiler:** move next, child and nthChild before the setInsertionState ([d12a086](https://github.com/vuejs/vue-jsx-vapor/commit/d12a086739360bd3dafafd663191bc743208eb22))

## [2.1.2](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.1...v2.1.2) (2025-03-17)

### Bug Fixes

- **compiler:** remove log ([a1b9df0](https://github.com/vuejs/vue-jsx-vapor/commit/a1b9df07bc735ecaf45859af9477d9c9c05f653a))

## [2.1.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.1.0...v2.1.1) (2025-03-17)

### Bug Fixes

- **compiler:** missing modifiers ([32849a7](https://github.com/vuejs/vue-jsx-vapor/commit/32849a73c28f7da97dfc868f11d7a4aa0f45e4fe))
- **compiler:** remove empty modifiers ([dce2e83](https://github.com/vuejs/vue-jsx-vapor/commit/dce2e83d6892a47ef5a3a6132305bfed6e619269))
- **compiler:** use setInsertionState instead of insert ([2fae757](https://github.com/vuejs/vue-jsx-vapor/commit/2fae757c4323b93466cf233187b64968659c043c))

### Features

- **compiler:** support empty expression for event with modifiers ([187bf8c](https://github.com/vuejs/vue-jsx-vapor/commit/187bf8c1f0dbad4f726d48a10a9d487e46277f33))

# [2.1.0](https://github.com/vuejs/vue-jsx-vapor/compare/v2.0.1...v2.1.0) (2025-03-16)

### Bug Fixes

- lint ([9b7737d](https://github.com/vuejs/vue-jsx-vapor/commit/9b7737db48030f03a1816b162f3899e683ed8c27))

### Features

- **vue-jsx-vapor:** add jsxImportSource support ([b5e051d](https://github.com/vuejs/vue-jsx-vapor/commit/b5e051d14062b62f4e46e10b164997d443db08e2))

## [2.0.1](https://github.com/vuejs/vue-jsx-vapor/compare/v2.0.0...v2.0.1) (2025-03-12)

### Features

- **macros:** add semicolon prefix for defineExpose ([1f7171e](https://github.com/vuejs/vue-jsx-vapor/commit/1f7171e951543a71dc9a51250afcf448e6632e57))

# [2.0.0](https://github.com/vuejs/vue-jsx-vapor/compare/v1.7.0...v2.0.0) (2025-03-12)

# [1.7.0](https://github.com/vuejs/vue-jsx-vapor/compare/v1.6.0...v1.7.0) (2025-03-11)

### Bug Fixes

- lint ([a93b1e0](https://github.com/vuejs/vue-jsx-vapor/commit/a93b1e0f511a2f739d765b922383a09a64f19ae0))

# [1.6.0](https://github.com/vuejs/vue-jsx-vapor/compare/v1.5.0...v1.6.0) (2025-03-10)

### Features

- **volar:** auto infer type for useRef ([0e44f13](https://github.com/vuejs/vue-jsx-vapor/commit/0e44f131a0138f869c0ffd17e24b04a3e93c0c5f))

# [](https://github.com/vuejs/vue-jsx-vapor/compare/v1.0.9...v) (2025-03-09)

### Bug Fixes

- **babel:** compatibility with CommonJS ([00744bc](https://github.com/vuejs/vue-jsx-vapor/commit/00744bcd669830f99af864aa37bb6061ebde294b))
- **babel:** prevent slot errors by excluding conditional expressions ([c8b0171](https://github.com/vuejs/vue-jsx-vapor/commit/c8b01717545303100eee45710e3b508804ad8ea9))
- build error ([7bea325](https://github.com/vuejs/vue-jsx-vapor/commit/7bea325bbc8298e63fb80bb88288e1216b14e5f6))
- **compiler:** prevent handle comment node for v-slot ([5919124](https://github.com/vuejs/vue-jsx-vapor/commit/5919124be144fc0601cd831544e78a0caf736629))
- correct export path for api ([a6ec3a3](https://github.com/vuejs/vue-jsx-vapor/commit/a6ec3a33aa486220bd317f43b8b1f26afa62eefb))
- lint ([1289392](https://github.com/vuejs/vue-jsx-vapor/commit/12893921d9f004d31db8f99362ac71a29bebd68e))
- lint ([73c3534](https://github.com/vuejs/vue-jsx-vapor/commit/73c3534853f5580c5ccee8c5493478b6627fe848))
- lint ([1d08537](https://github.com/vuejs/vue-jsx-vapor/commit/1d08537f023ae6f4392a1fe1e7d349c1164f79cf))
- lint ([03a7140](https://github.com/vuejs/vue-jsx-vapor/commit/03a7140b6e89cd34fa6eb746323281e39ede74d4))
- lint ([b9edbb7](https://github.com/vuejs/vue-jsx-vapor/commit/b9edbb7f2c5e306a71555d13baf27b0246ba6257))
- lint ([1cda436](https://github.com/vuejs/vue-jsx-vapor/commit/1cda436714faf3f79405771a060f79b3aa4ea804))
- lint ([ba64de1](https://github.com/vuejs/vue-jsx-vapor/commit/ba64de187f672d9e17f21c4054825f84fa9cfc91))
- lint ([2abc350](https://github.com/vuejs/vue-jsx-vapor/commit/2abc35088596499343fbd49992dadda727b9fa4b))
- remove any ([abf0d0c](https://github.com/vuejs/vue-jsx-vapor/commit/abf0d0c6a1ea4991f1627a251163d8a3bc22ef87))
- typecheck ([ecbbbab](https://github.com/vuejs/vue-jsx-vapor/commit/ecbbbab33145e633561405847efd4bf7cf229c98))
- typecheck ([31787c2](https://github.com/vuejs/vue-jsx-vapor/commit/31787c2028c53300b5128910d0a8d51e0c41cb27))
- **unplugin:** correct type for raw.ts ([ba206e6](https://github.com/vuejs/vue-jsx-vapor/commit/ba206e61d66bd73d0fd3c00ef9061c711c592457))
- **unplugin:** typecheck ([ab8cbfe](https://github.com/vuejs/vue-jsx-vapor/commit/ab8cbfeba1cb4bd2a05f201908c5b2259e223d77))

### Features

- add interop mode ([f46592c](https://github.com/vuejs/vue-jsx-vapor/commit/f46592c2913d484511d2e067fb079bd3d7a68312))
- **babel:** support nested source maps ([3e69eba](https://github.com/vuejs/vue-jsx-vapor/commit/3e69eba92a2a5be9a21fc85b6433f1008850d851))
- **babel:** support source map ([17d7ea7](https://github.com/vuejs/vue-jsx-vapor/commit/17d7ea708c8a313e3811312c348a55b1abce7a6c))
- **compiler:** remove babel/parser ([ac494d1](https://github.com/vuejs/vue-jsx-vapor/commit/ac494d1ea62ca4f61bc8d0ceee9bc47e1f06e606))
- **compiler:** support native v-if directive ([18b77fc](https://github.com/vuejs/vue-jsx-vapor/commit/18b77fc49df3a500fafa67ebd69ada729bcb7ab1))
- **compiler:** support native v-slot directive ([9db436d](https://github.com/vuejs/vue-jsx-vapor/commit/9db436dd04e8e8214c3d179586a3b80f63a52777))
- **compiler:** support nested component slot ([a17e04e](https://github.com/vuejs/vue-jsx-vapor/commit/a17e04ebb5ecbe8d7b7fd37206ba1fc083351e03))
- **compiler:** support string source ([4293948](https://github.com/vuejs/vue-jsx-vapor/commit/42939489c6d89d5dce1e7d9c2640ec8c07f3ab44))
- **compiler:** support v-once directive ([16a6b49](https://github.com/vuejs/vue-jsx-vapor/commit/16a6b49ea976209adfb50abd84d24c5bd4641326))
- **compiler:** support v-text directive ([e1445ae](https://github.com/vuejs/vue-jsx-vapor/commit/e1445ae907837351fe64419173c1bd10b8e29600))
- introducing babel-plugin ([dd2e384](https://github.com/vuejs/vue-jsx-vapor/commit/dd2e3840030e3b35b682baa6ea4d84516f7de556))
- support AST node compilation ([06eb0a3](https://github.com/vuejs/vue-jsx-vapor/commit/06eb0a3a8e8247a1c9c93113a958dd1cdd1cf47b))
- **unplugin:** add filename option for source map ([10a6909](https://github.com/vuejs/vue-jsx-vapor/commit/10a69095e16f642993eee760d5b44f7d6f0b658f))
- **unplugin:** add volar plugin ([7bf1284](https://github.com/vuejs/vue-jsx-vapor/commit/7bf1284468483f3567aad6466d363ae2928d6a6c))
- **unplugin:** expose raw to support browser environments ([4dc2ffc](https://github.com/vuejs/vue-jsx-vapor/commit/4dc2ffcce47f888cfb6f9f66ef1b2863401b606d))

### Reverts

- **unplugin:** add effectScope for helper code ([dfb640b](https://github.com/vuejs/vue-jsx-vapor/commit/dfb640b30c59ee0103a84e73f40ba803a25050e9))
- vue/vapor ([ea9f738](https://github.com/vuejs/vue-jsx-vapor/commit/ea9f738f6ce1a580d14c0518df29d8cae1041434))
