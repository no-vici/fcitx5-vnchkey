cask "vnchkey" do
  version "0.5.0"
  sha256 "086655cbe5fdd8e3a8d9b53a171a254639957ae48e2fe14e5cfc68c8304d99ed"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
