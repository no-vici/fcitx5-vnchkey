cask "vnchkey" do
  version "0.6.0"
  sha256 "26f43c51aefb3442d27324e7d9da046e9bd0621805c1475e776f1c8c6d40f04d"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
