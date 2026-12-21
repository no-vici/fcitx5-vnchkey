cask "vnchkey" do
  version "0.6.0"
  sha256 "79dd08dfb2ff9f3901d600142007b221da93ea10bc33a5fdaa187525d029b5b0"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
