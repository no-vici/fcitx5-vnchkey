cask "vnchkey" do
  version "0.6.0"
  sha256 "e425ee8788f38fd0f7f4a4f49c017cb000d8bce278a0ada22600fb9c89304d43"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
