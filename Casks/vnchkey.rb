cask "vnchkey" do
  version "0.6.0"
  sha256 "c18e452a36369fe7b22e2d37453acd4c51d5d6383f754097952f4d363da654d8"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
