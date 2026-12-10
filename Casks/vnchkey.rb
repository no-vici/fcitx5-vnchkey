cask "vnchkey" do
  version "0.5.0"
  sha256 "8ca1d787e44923a481bd119c8cec566e38b7c3b3dff64132f2e792c805bfa930"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
