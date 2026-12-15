cask "vnchkey" do
  version "0.5.0"
  sha256 "5667b278ce407d1ec6444b0a7dacb5d89167c72c27b79eb89bbcab287ecedbfc"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
