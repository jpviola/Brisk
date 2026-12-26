# Extra settings for release builds, after dev-env.ps1: . .\scripts\release-env.ps1
# Compilers write the libraries' source paths into brisk.dll, and cargo's usual folder is
# under C:/Users/<name>. A cargo folder of its own keeps the user name out of a release;
# its own target folder keeps development builds, which do have those paths, out of it too.
# scripts/check_private_paths.py checks the result. The names are short: CEF's C++ build
# fails when paths get too long (C1083).
$env:CARGO_HOME = 'C:/brisk-build/cargo'
$env:CARGO_TARGET_DIR = 'C:/brisk-build/rel'
