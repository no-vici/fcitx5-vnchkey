cask "vnchkey" do
  version "0.5.0"
  sha256 "9616ef265915c4cabbaf23ce33bc6dea8d37807d0f303fe0445b88d0bce620d7"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
