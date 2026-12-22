# SmartArt coverage

Saved SmartArt drawings use the shared OfficeArt shape, connector, picture, group, paint, and transform pipeline. Support is determined by the drawing primitives in the saved cache, rather than a list of diagram layout names. The semantic data, layout, style, colors, cached drawing, and relationships remain preserved separately.

The adapters preserve integer frame extents and resolve saved drawings within their relationship scope. Both adapters treat the cached text as authoritative. Empty or absent text bodies remain empty. When the entire drawing is unavailable, the adapter returns semantic labels with a layout warning.

The DOCX adapter uses theme fonts, theme colors and saved wrapping. Paragraph spacing, bullets, mixed formatting and precise text fitting can still differ from Word. The renderer does not execute arbitrary DiagramML layout programs.
