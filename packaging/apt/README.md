# Brisk's apt repository

School computers get Brisk updates from a signed apt repository: plain files on the
`gh-pages` branch, served by GitHub Pages at `https://jpviola.github.io/Brisk`. There is no
server and no cost. Only the owner holds the signing key.

> **Open question (owner): where the package is hosted.** GitHub refuses any pushed file
> over 100 MB and Pages doesn't serve Git LFS files, but the Brisk `.deb` is about 148 MB.
> So the whole repository can't live on `gh-pages` as described below.
> `release-linux.sh` warns when a file is over the limit. Two ways out:
> - Host the whole repository (`dists/` and `pool/`) somewhere that allows large files:
>   object storage behind a custom domain, packagecloud, or the openSUSE Build Service.
>   apt needs both under one base URL.
> - Or skip apt for now and attach the `.deb` to each GitHub release.
>
> Either way, the URL in the school guides and below changes with the choice.

## Once: the signing key (owner)

On your own computer, not in the repository:

    gpg --quick-gen-key "Brisk archive signing key" ed25519 sign 5y
    gpg --list-secret-keys --keyid-format long     # note the key's fingerprint
    gpg --export-secret-keys --armor FINGERPRINT > /media/usb/brisk-archive-key.asc

Keep that backup offline (a USB stick or a password manager), with the key's passphrase.
Losing the key means school computers stop getting updates until IT installs a new keyring by
hand. If it leaks, someone could sign a fake update: make a new key, publish the new keyring,
and tell schools to replace theirs.

## Once: the branch and GitHub Pages (owner)

    git worktree add ../brisk-gh-pages --orphan gh-pages

Then, on GitHub, Settings > Pages: deploy from the `gh-pages` branch, folder `/`.

## Each release

On Ubuntu 22.04 (the WSL build system), after the Windows release steps in README.md:

    scripts/release-linux.sh VERSION --key FINGERPRINT --repo-dir ../brisk-gh-pages

It builds the `.deb` (with the release gates: approved lists, reviewed Spanish), adds it to
`pool/main/b/brisk/`, rewrites `dists/stable/` (`Packages`, `Release`, signed `InRelease` and
`Release.gpg`) and exports the public key to `brisk-archive-keyring.gpg`. It refuses without
`--key`, or when gpg doesn't hold that secret key. It never pushes. Publishing is yours:

    cd ../brisk-gh-pages && git add -A && git commit -m "Brisk VERSION" && git push

Also attach the `.deb` to the GitHub release, for schools that install it by hand.

Old packages stay in `pool/`, so a school can still install an earlier version. Remove them
when the branch gets big; each `.deb` is about 150 MB.

## What IT adds on each computer

    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list
    sudo apt update && sudo apt install brisk

The keyring file comes from `https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg`. The
school guide (`docs/school-guide/`) gives these steps to IT.

## Checking it

`scripts/test-apt.sh` signs throwaway repositories with throwaway keys and checks, in a
Debian 12 container, that apt installs 0.1.0, upgrades to 0.1.1, and refuses a repository
signed with another key.
