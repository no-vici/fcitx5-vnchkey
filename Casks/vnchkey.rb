cask "vnchkey" do
  version "0.6.0"
  sha256 "a1696fceecdfa8381636d28f21390c938b8b847d19d08cf682fe36bf379c508c"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
