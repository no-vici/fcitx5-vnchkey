cask "vnchkey" do
  version "0.6.0"
  sha256 "c0de06cef910cd1d75b52192382ac06034c38caa9513ffd77030faed3cdb9a2d"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
