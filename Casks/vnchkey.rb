cask "vnchkey" do
  version "0.6.0"
  sha256 "6dadf47c7fad0d7ae1db15685c5dbaae9b8b65639bc4b531915a8d59f68a1efd"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
