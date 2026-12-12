cask "vnchkey" do
  version "0.5.0"
  sha256 "ebf53ed5f537c10c781d479b32658b015d8fabb412fdc8bdcb53de69d70566c3"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
