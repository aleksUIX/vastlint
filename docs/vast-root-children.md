# The VAST root accepts Ad and Error elements

`VAST-2.0-root-unknown-child` is an error in VASTlint 0.18.0 and later. It applies to VAST 2.0 through 4.4, including VAST embedded in VMAP. The rule follows the root content model in IAB VAST 4.2 section 3.2.

A misspelled container can make an ad response look empty. For example, the validator flags `/VAST/Ads` in this document.

```xml
<VAST version="4.2">
  <Ads/>
</VAST>
```

For an ad response, put each `Ad` directly under `VAST` and supply exactly one `InLine` or `Wrapper` per ad. For an intentional no-ad response, remove the misspelled element.

```xml
<VAST version="4.2"/>
```

An error beacon can also be a direct child of `VAST`. The existing rule for mixing ads and error beacons still applies. The new check ignores metadata in a separate XML namespace.
