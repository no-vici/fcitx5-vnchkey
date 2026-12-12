cask "vnchkey" do
  version "0.5.0"
  sha256 "5e0d03a64d781833fe664908e7fa275be40c662c8612d57d0b504a043d26ef9d"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
