cask "vnchkey" do
  version "0.6.0"
  sha256 "48005c7342cac3901c2d169b1d61c2966f211db1f590a35e02f41592e404d791"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
