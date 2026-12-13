# 紧凑主题控件与雅色 2.0 - Reflection

Build62 completed the theme slice without changing the user's stored selection. Keeping 雅色 2.0 under a separate official package ID preserves the existing 雅色 1.1.0 and allows an explicit choice; the actual profile remained at revision 433 across the normal app replacement. Isolated native-window runners cover the new settings controls and both package identities, while the real-profile screenshot/readback proves the shipped build uses the user's existing bindings. `DESIGN.md` and the theme-bindings ADR now state the two-version coexistence boundary. The only build warnings are the pre-existing pinyin direct-dispatch helpers and deprecated Finder Services pasteboard API; this task did not touch pinyin or Finder Services.

Method Pack output does not grant completion authority.
