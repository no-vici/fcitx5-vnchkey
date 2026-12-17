cask "vnchkey" do
  version "0.6.0"
  sha256 "26dcb3dbf24bd859c136a7879eca904ea784b6302aac7b545a7f7ebd8506cddf"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
