class PiClock < Formula
  desc "Terminal clock that displays time as multiples of pi"
  homepage "https://github.com/RUdolf1517/pi-clock"
  version "0.2.0"
  license "MIT"

  livecheck do
    url :homepage
    strategy :github_latest
  end

  on_macos do
    on_arm do
      url "https://github.com/RUdolf1517/pi-clock/releases/download/v0.2.0/pi-clock-aarch64-apple-darwin.tar.gz"
      sha256 "4acc2bf6de55866986fdd960d2741ef94c5395f2d44749945b043c6d645001e0"
    end
    on_intel do
      url "https://github.com/RUdolf1517/pi-clock/releases/download/v0.2.0/pi-clock-x86_64-apple-darwin.tar.gz"
      sha256 "34fd32c1caef623e1b729cd4ec69b536ba572dd5c8b533102296f89de9f68e32"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/RUdolf1517/pi-clock/releases/download/v0.2.0/pi-clock-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "98474601aa0d6287c6d02dfa576194283ec46dce0e653afcb1ca6c3ea48ffe27"
    end
    on_arm do
      url "https://github.com/RUdolf1517/pi-clock/releases/download/v0.2.0/pi-clock-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "d0e0949e3b1081c47ffa3e49a64ebaa7b3ce8e87e66ebeaefb7569d4ea383239"
    end
  end

  def install
    bin.install "pi-clock"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pi-clock version")
  end
end
