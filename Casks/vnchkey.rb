cask "vnchkey" do
  version "0.6.0"
  sha256 "d57f826a66f506cfabc23f9adf4a93eec6e64016c82a2f41b87838eceb376ba9"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
