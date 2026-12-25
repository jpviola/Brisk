> 翻訳の下書き：この言語を話す人のレビュー待ちです。

# 学校のコンピューター室で Brisk を使う

Brisk は、成人向けサイトや有害なサイト、広告、トラッカーをブロックするウェブブラウザーです。
コンピューター室では、1 つの設定ファイル `/etc/brisk/school.json` が、そのコンピューターを使う
すべての生徒のルールを決めます。生徒はこのファイルを変更できません。先生は部屋の PIN を使って、
ブロックされたサイトを 1 台のコンピューターで深夜 0 時まで許可できます。

## 1. Brisk をインストールする

Brisk は 64 ビット PC 上の Ubuntu 22.04 と 24.04、Debian 12、Linux Mint 21 と 22 で動きます。

    sudo apt install ./brisk_VERSION_amd64.deb

apt で更新を受け取るには、各コンピューターに Brisk のソースを一度だけ追加します：

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

その後は `sudo apt update && sudo apt upgrade` で、Brisk がシステムのほかの部分と一緒に更新されます。

## 2. 部屋のファイルを作る

Brisk が入っているどのコンピューターでも：

    brisk --make-school-file school.json

生徒の年齢層（`child`、`teen`、`adult` のいずれか）と、部屋の PIN を 2 回たずねます。部屋の PIN は
8〜12 桁の数字です。ファイルに保存されるのは PIN のハッシュだけで、PIN そのものは保存されません。

いくつかのサイトを常に許可または常にブロックするには、テキストエディターでファイルに追加します：

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. 各コンピューターにファイルをコピーする

    sudo install -m 0644 -o root school.json /etc/brisk/

ファイルの所有者は root です。生徒は読めますが、変更はできません。Brisk は起動するたびにこの
ファイルを読みます。ファイルが壊れている場合、Brisk はファイルが直るまで最も厳しい設定を使います：
年齢層は `child`、許可サイトなし、先生の PIN なしです。

ルールを変えるには、新しいファイルを作ってもう一度コピーします。ファイルを削除すると、Brisk は通常の
家庭向けの使い方に戻ります。パッケージを削除または完全削除（purge）しても `/etc/brisk/school.json` は
残ります。これは学校のファイルで、パッケージのものではないからです。

## 4. 部屋での使い方

- ブロックされたページには「先生に頼む」と表示されます。先生が PIN を入力して「今日だけ許可する」を
  選ぶと、そのサイトはそのコンピューターで深夜 0 時まで、または Brisk が再起動するまで開けます。
- 「ファミリー設定」ページには部屋の設定が表示され、Brisk の中では誰も変更できません。

## 5. Brisk を唯一のブラウザーにする

- コンピューター全体の既定のブラウザーを Brisk にします：

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  生徒のアカウントごとにも設定します：

      xdg-settings set default-web-browser brisk.desktop

- ほかのブラウザーを削除します。たとえば `sudo apt remove firefox`（Ubuntu では
  `sudo snap remove firefox` も）。
- 生徒には管理者ではなく標準アカウントを使わせます。ほかのブラウザーのインストールや `/etc` の
  変更ができなくなります。

## 6. 既知の制限

- **PIN は推測される可能性があります。** Brisk は生徒のアカウントで動くため、生徒は部屋のファイルを
  読めます。ファイルをコピーした生徒は、別のコンピューターで PIN を試せます。入力ミスによるロックは
  キーボードでの推測を遅らせるだけで、再起動すると解除されます。そのため部屋の PIN は 8〜12 桁です。
  たとえ PIN が推測されても、許可されるのは 1 台のコンピューターの 1 サイトだけで、深夜 0 時か次の
  再起動までです。部屋のルールが変わることはありません。
- **Brisk が守るのは Brisk でのブラウジングだけです。** ほかのブラウザーを削除し、標準アカウントを
  使ってください。
- **共有の生徒アカウントでは、メモや絵も共有されます。** それが問題になる場合は、クラスや生徒ごとに
  アカウントを分けてください。
