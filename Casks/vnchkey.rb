cask "vnchkey" do
  version "0.5.0"
  sha256 "c3fd5039e51164573d6c6a16ca49b02443c0bbb4cad7d1d0e04a022758834d72"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
