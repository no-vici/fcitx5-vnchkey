cask "vnchkey" do
  version "0.6.0"
  sha256 "f304ea86306f77043e6472b339cd615f465fa9c5799463bb0377792bc612898a"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
