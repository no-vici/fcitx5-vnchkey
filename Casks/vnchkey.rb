cask "vnchkey" do
  version "0.5.0"
  sha256 "2967b421019caddef33f5bdd1e89b7b73adedf35b52ebcbbe644b9a6729aa042"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
