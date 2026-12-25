> 번역 초안: 이 언어를 쓰는 사람의 검토를 기다리고 있습니다.

# 학교 컴퓨터실에서 Brisk 사용하기

Brisk는 성인 사이트와 유해한 사이트, 광고, 추적기를 차단하는 웹 브라우저입니다. 컴퓨터실에서는
설정 파일 하나, `/etc/brisk/school.json`이 그 컴퓨터를 쓰는 모든 학생의 규칙을 정합니다. 학생은
이 파일을 바꿀 수 없습니다. 선생님은 컴퓨터실 PIN으로 차단된 사이트 하나를 컴퓨터 한 대에서
자정까지 허용할 수 있습니다.

## 1. Brisk 설치하기

Brisk는 64비트 PC의 Ubuntu 22.04와 24.04, Debian 12, Linux Mint 21과 22에서 실행됩니다.

    sudo apt install ./brisk_VERSION_amd64.deb

apt로 업데이트를 받으려면 각 컴퓨터에 Brisk 소스를 한 번 추가하세요:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

그 뒤로는 `sudo apt update && sudo apt upgrade`가 Brisk를 시스템의 나머지와 함께 업데이트합니다.

## 2. 컴퓨터실 파일 만들기

Brisk가 설치된 아무 컴퓨터에서:

    brisk --make-school-file school.json

학생의 연령대(`child`, `teen`, `adult` 중 하나)와 컴퓨터실 PIN을 두 번 묻습니다. 컴퓨터실 PIN은
8~12자리 숫자입니다. 파일에는 PIN의 해시만 저장되고, PIN 자체는 저장되지 않습니다.

어떤 사이트를 항상 허용하거나 항상 차단하려면 텍스트 편집기로 파일에 추가하세요:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. 각 컴퓨터에 파일 복사하기

    sudo install -m 0644 -o root school.json /etc/brisk/

파일의 소유자는 root입니다. 학생은 읽을 수 있지만 바꿀 수는 없습니다. Brisk는 시작할 때마다 이
파일을 읽습니다. 파일이 손상되면 Brisk는 파일이 고쳐질 때까지 가장 엄격한 설정을 씁니다: 연령대
`child`, 허용된 사이트 없음, 선생님 PIN 없음.

규칙을 바꾸려면 새 파일을 만들어 다시 복사하세요. 파일을 지우면 Brisk는 일반 가정용 사용으로
돌아갑니다. 패키지를 제거하거나 완전히 삭제(purge)해도 `/etc/brisk/school.json`은 남습니다. 패키지가
아니라 학교의 파일이기 때문입니다.

## 4. 컴퓨터실에서

- 차단된 페이지에는 "선생님에게 요청"이 표시됩니다. 선생님이 PIN을 입력하고 "오늘만 허용"을 고르면
  그 사이트는 그 컴퓨터에서 자정까지, 또는 Brisk가 다시 시작될 때까지 열립니다.
- "가족 설정" 페이지에는 컴퓨터실 설정이 표시되며, Brisk 안에서는 아무도 바꿀 수 없습니다.

## 5. Brisk를 유일한 브라우저로 만들기

- 컴퓨터 전체의 기본 브라우저를 Brisk로 정하세요:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  학생 계정마다도 정하세요:

      xdg-settings set default-web-browser brisk.desktop

- 다른 브라우저를 제거하세요. 예: `sudo apt remove firefox` (Ubuntu에서는
  `sudo snap remove firefox`도).
- 학생에게는 관리자 계정이 아닌 일반 계정을 주세요. 그러면 다른 브라우저를 설치하거나 `/etc`를
  바꿀 수 없습니다.

## 6. 알려진 한계

- **PIN은 추측될 수 있습니다.** Brisk가 학생 계정으로 실행되므로 학생은 컴퓨터실 파일을 읽을 수
  있습니다. 파일을 복사한 학생은 다른 컴퓨터에서 PIN을 시도해 볼 수 있습니다. 잘못 입력했을 때의
  잠금은 키보드에서의 추측만 늦출 뿐이고, 다시 시작하면 풀립니다. 그래서 컴퓨터실 PIN은 8~12자리입니다.
  PIN이 추측되더라도 허용되는 것은 컴퓨터 한 대의 사이트 하나뿐이고, 자정이나 다음 재시작까지입니다.
  컴퓨터실 규칙은 절대 바뀌지 않습니다.
- **Brisk는 Brisk 안의 브라우징만 보호합니다.** 다른 브라우저를 제거하고 일반 계정을 쓰세요.
- **함께 쓰는 학생 계정은 메모와 그림도 함께 씁니다.** 이것이 중요하다면 반이나 학생마다 계정을
  따로 주세요.
