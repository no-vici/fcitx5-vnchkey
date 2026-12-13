cask "vnchkey" do
  version "0.5.0"
  sha256 "81c97921b69c1c01a55d1083612eb18276e1dcea9c04c40770d8a1265f73dfa9"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
