> 翻译草稿：等待母语人士审校。

# 在学校机房使用 Brisk

Brisk 是一款网页浏览器，可以拦截成人网站和有害网站、广告以及跟踪器。在机房里，一个设置文件
`/etc/brisk/school.json` 为这台电脑上的所有学生规定规则。学生无法修改它。老师输入机房的 PIN，
就可以让一台电脑上的一个被拦截网站在午夜之前开放。

## 1. 安装 Brisk

Brisk 可在 64 位电脑上的 Ubuntu 22.04 和 24.04、Debian 12 以及 Linux Mint 21 和 22 上运行。

    sudo apt install ./brisk_VERSION_amd64.deb

要通过 apt 获取更新，请在每台电脑上添加一次 Brisk 的软件源：

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

之后，`sudo apt update && sudo apt upgrade` 会把 Brisk 和系统其他部分一起更新。

## 2. 制作机房文件

在任意一台装有 Brisk 的电脑上运行：

    brisk --make-school-file school.json

它会询问学生的年龄段（`child`、`teen` 或 `adult`），并让你输入两次机房 PIN。机房 PIN 为 8 到
12 位数字。文件只保存 PIN 的哈希值，从不保存 PIN 本身。

如果要始终允许或始终拦截某些网站，请用文本编辑器把它们加入文件：

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. 把文件复制到每台电脑

    sudo install -m 0644 -o root school.json /etc/brisk/

文件归 root 所有：学生可以读取，但不能修改。Brisk 每次启动时都会读取它。如果文件损坏，Brisk 会
使用最严格的设置：`child` 年龄段、没有允许的网站、没有老师 PIN，直到文件修好为止。

要更改规则，请制作新文件并重新复制。删除文件后，Brisk 会回到普通的家庭用法。卸载或彻底清除
（purge）软件包都会保留 `/etc/brisk/school.json`：它是学校的文件，不属于软件包。

## 4. 在机房里

- 被拦截的页面会显示“请老师帮忙”。老师输入 PIN 并选择“今天允许访问”：这个网站会在这台电脑上
  开放到午夜，或者开放到 Brisk 重新启动。
- “家庭设置”页面会显示机房的设置，任何人都无法在 Brisk 里更改。

## 5. 让 Brisk 成为唯一的浏览器

- 把 Brisk 设为整台电脑的默认浏览器：

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  并为每个学生账户设置：

      xdg-settings set default-web-browser brisk.desktop

- 删除其他浏览器，例如 `sudo apt remove firefox`（在 Ubuntu 上还要运行
  `sudo snap remove firefox`）。
- 给学生使用标准账户，而不是管理员账户，这样他们就无法安装其他浏览器，也无法修改 `/etc`。

## 6. 已知限制

- **PIN 可能被猜出。** 学生可以读取机房文件，因为 Brisk 以他们的账户运行。复制了文件的学生可以
  在另一台电脑上尝试 PIN。输错多次后的锁定只能减慢在键盘上的猜测，而且重启后就会清除。所以机房
  PIN 为 8 到 12 位数字。即使 PIN 被猜出，也只能让一个网站在一台电脑上开放到午夜或下次重启，
  永远不会改变机房的规则。
- **Brisk 只保护在 Brisk 里的浏览。** 请删除其他浏览器并使用标准账户。
- **共用的学生账户会共享笔记和绘图。** 如果这很重要，请给每个班级或每位学生单独的账户。
