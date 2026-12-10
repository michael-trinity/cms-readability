# readability

A module for [laravel-rust-cms](https://github.com/michael-trinity/laravel-rust-cms): readability checks in the page editor's Checks panel.

- Sentences longer than 35 words
- Paragraphs longer than 150 words
- Bodies over 600 words with no subheadings

All three are warnings, so nothing is held back from publishing. Japanese, Chinese and Korean characters count as half a word each.

```shell
npm run module:add github:michael-trinity/cms-readability
```

`READABILITY_ENABLED=false` switches it off.
