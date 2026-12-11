Wrapper plugin that formats [Cedar](https://www.cedarpolicy.com) policy files via [cedar-policy-formatter](https://github.com/cedar-policy/cedar).

Formats .cedar files.

## Install and setup

In your project's directory with a dprint.json file, run:

```shellsession
dprint add cedar
```

This will update your config file to have an entry for the plugin. Then optionally specify a `"cedar"` property to add configuration:

```jsonc
{
  "cedar": {
    // cedar's config goes here
  },
  "plugins": [
    "npm:@dprint/cedar@x.x.x"
  ]
}
```
