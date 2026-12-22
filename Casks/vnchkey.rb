cask "vnchkey" do
  version "0.7.0"
  sha256 "6aaa5dab1563f67ec343f3f53eb624836ce3e91a9737a3385e38e43340adc506"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
