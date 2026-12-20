cask "vnchkey" do
  version "0.6.0"
  sha256 "402b7342cc1f9632ef85225204edd1dc9833d1020b67baa3ca705f2cd0483bb4"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
