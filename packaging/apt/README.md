# Brisk's apt repository

School computers get Brisk updates from a signed apt repository: plain files in a
Cloudflare R2 bucket, served at `https://apt.briskbrowser.org`. There is no server to run.
R2's free tier holds 10 GB, about 65 versions of the package, and doesn't charge for
downloads. Only the owner holds the signing key.

(GitHub Pages can't hold it: GitHub refuses files over 100 MB, and the `.deb` is about 148.)

## Once: the signing key (owner)

On your own computer, not in the repository:

    gpg --quick-gen-key "Brisk archive signing key" ed25519 sign 5y
    gpg --list-secret-keys --keyid-format long     # note the key's fingerprint
    gpg --export-secret-keys --armor FINGERPRINT > /media/usb/brisk-archive-key.asc

Keep that backup offline (a USB stick or a password manager), with the key's passphrase.
Losing the key means school computers stop getting updates until IT installs a new keyring by
hand. If it leaks, someone could sign a fake update: make a new key, publish the new keyring,
and tell schools to replace theirs.

## Once: the domain and the bucket (owner)

Register `briskbrowser.org` **before the school guides go out**. Whoever controls that
address could give schools a different key, so keep it renewed (turn on auto-renew) and use
two-step sign-in on the Cloudflare account.

1. In Cloudflare, register the domain, or add it as a site if you registered it elsewhere.
2. Create an R2 bucket named `brisk-apt`. Leave its public `r2.dev` address off.
3. In the bucket's settings, add the custom domain `apt.briskbrowser.org`.
4. Add a Cache Rule: when the hostname is `apt.briskbrowser.org` and the path starts with
   `/dists/`, bypass the cache. (`publish-linux.sh` also marks these files `no-cache`.)
5. If Bot Fight Mode is on for the domain, turn it off: apt isn't a browser and could be
   blocked.
6. Create an R2 API token with **Object Read & Write** on the `brisk-apt` bucket only.
7. On the build system, install rclone from <https://rclone.org/downloads/> (Ubuntu 22.04's
   own is too old to know Cloudflare) and put this in `~/.config/rclone/rclone.conf`:

       [r2]
       type = s3
       provider = Cloudflare
       access_key_id = ...
       secret_access_key = ...
       region = auto
       endpoint = https://ACCOUNT_ID.r2.cloudflarestorage.com
       no_check_bucket = true

   Then run `chmod 600 ~/.config/rclone/rclone.conf`. The token never goes in this repository.
   If publishing later stops with "is a file not a directory", the token or endpoint is wrong.

## Each release

On Ubuntu 22.04 (the WSL build system), after the Windows release steps in README.md:

    scripts/release-linux.sh VERSION --key FINGERPRINT

It builds the `.deb` (with the release gates: approved lists, reviewed Spanish), adds it to
`pool/main/b/brisk/`, rewrites `dists/stable/` (`Packages`, `Release`, signed `InRelease` and
`Release.gpg`) and exports the public key to `brisk-archive-keyring.gpg`. It refuses without
`--key`, or when gpg doesn't hold that secret key. It never publishes. That is yours:

    scripts/publish-linux.sh r2:brisk-apt

It checks the signature, uploads the package, then the signed index last. It never deletes
anything and won't replace a package already published: a changed package needs a new version.
Afterwards, check it on a computer that has the source: `sudo apt update && apt policy brisk`.

Also attach the `.deb` to the GitHub release, for schools that install it by hand.

Keep `build/apt-repo` between releases: the index lists the packages in that folder, so an
earlier version missing from it can't be installed through apt. If the folder is lost, get it
back with `rclone copy r2:brisk-apt build/apt-repo`. When the bucket nears 10 GB, remove the
oldest `.deb` from both places after publishing an index without it.

## What IT adds on each computer

    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://apt.briskbrowser.org stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list
    sudo apt update && sudo apt install brisk

The keyring file comes from `https://apt.briskbrowser.org/brisk-archive-keyring.gpg`. The
school guide (`docs/school-guide/`) gives these steps to IT.

## Checking it

`scripts/test-apt.sh` signs throwaway repositories with throwaway keys and checks, in a
Debian 12 container, that apt installs 0.1.0, upgrades to 0.1.1, and refuses a repository
signed with another key. It also checks `publish-linux.sh`, publishing to plain folders, and
that every school guide uses the right address. It needs rclone.
