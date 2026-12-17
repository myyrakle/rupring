pub const DOCS_INDEX_HTML: &str = r###"
<!doctype html>
<html>
<head>
<title>Rupring - Scalar API Reference</title>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
</head>
<body>
<div id="app"></div>
<script src="/docs/scalar-api-reference.js"></script>
<script>
Scalar.createApiReference('#app', {
    url: '/openapi.json',
    withDefaultFonts: false,
})
</script>
</body>
</html>
"###;
