cask "vnchkey" do
  version "0.6.0"
  sha256 "7c7612348e44bf1545a846ccf3c86a33db240854504b4df89f01f7ac6a054ce5"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
