cask "vnchkey" do
  version "0.6.0"
  sha256 "8d2983f75429566cda1b65a4853e0e642bc92d594d47d61df03a010b8f419d2a"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
