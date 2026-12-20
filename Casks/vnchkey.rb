cask "vnchkey" do
  version "0.6.0"
  sha256 "60f38333dc03bf4cfb1fd0bfdcb42b6e454116ad0ac68bcf37706ca4acf4e3a3"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
