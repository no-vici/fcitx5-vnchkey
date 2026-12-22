cask "vnchkey" do
  version "0.7.0"
  sha256 "6159fa1aa6bb69c41b1dc49b759cb1617dfea37bbb39ba395a355ab5ffc28a18"

  url "https://github.com/no-vici/fcitx5-vnchkey/releases/download/v#{version}/vnchKey-#{version}.dmg"
  name "vnchKey"
  desc "Vietnamese Input Method Engine (Telex, VNI, VIQR) with smart English auto-restore"
  homepage "https://github.com/no-vici/fcitx5-vnchkey"

  app "vnchKey.app"
end
