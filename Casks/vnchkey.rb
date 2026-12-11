cask "vnchkey" do
  version "0.5.0"
  sha256 "f2d61e4da33ae986e1b602786ca4404dddf501912e31861dd92d391d4c6c0bae"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
