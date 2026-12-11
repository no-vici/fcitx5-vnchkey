cask "vnchkey" do
  version "0.5.0"
  sha256 "a24d76b1e7cd4e513923fb60cc79cae8b6cf4bf47fcc6322ff9cb3a06135a93d"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
