cask "vnchkey" do
  version "0.5.0"
  sha256 "16ea49e95440dadb1ed62509013061a22e5ad224da07ff90d1196c8fea0c0335"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
