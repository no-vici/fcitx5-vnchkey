cask "vnchkey" do
  version "0.5.0"
  sha256 "b540844ba9fd577dc88284efccca3b46666859e44d2ceb80e0be1807e0461e82"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
