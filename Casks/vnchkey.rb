cask "vnchkey" do
  version "0.5.0"
  sha256 "be9fca3af58a1fc1d177b8b71c8601127246da86559012ddcecade4243e03e34"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
