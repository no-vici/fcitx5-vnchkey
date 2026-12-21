cask "vnchkey" do
  version "0.6.0"
  sha256 "09ffaf3100ddf4777c763a375af2a66287ca7e8a84dad6e1fc2ee87fb07962a1"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
