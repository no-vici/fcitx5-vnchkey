APP_NAME = vnchKey
TARGET_DIR = ../target/release
BUILD_DIR = build
APP_BUNDLE = $(BUILD_DIR)/$(APP_NAME).app
CONTENTS = $(APP_BUNDLE)/Contents
MACOS_DIR = $(CONTENTS)/MacOS
RESOURCES_DIR = $(CONTENTS)/Resources

SWIFT_SOURCES = Sources/main.swift Sources/KeyTapManager.swift Sources/AXTextInjector.swift
BRIDGING_HEADER = Bridging-Header.h
DMG_NAME = $(BUILD_DIR)/$(APP_NAME)-0.4.0.dmg

.PHONY: all rust app dmg run clean

all: dmg

# 1. Build Rust FFI static library (Universal Binary: cả Intel x86_64 và Apple Silicon arm64)
rust:
	@echo "🔨 Đang biên dịch Rust FFI Universal Binary (x86_64 + arm64)..."
	cd .. && rustup target add aarch64-apple-darwin x86_64-apple-darwin 2>/dev/null || true
	cd .. && cargo build --release -p fcitx5-vnchkey-ffi --target aarch64-apple-darwin || true
	cd .. && cargo build --release -p fcitx5-vnchkey-ffi --target x86_64-apple-darwin || true
	@mkdir -p $(TARGET_DIR)
	@rm -f $(TARGET_DIR)/libfcitx5_vnchkey_ffi.dylib
	@if [ -f "../target/aarch64-apple-darwin/release/libfcitx5_vnchkey_ffi.a" ] && [ -f "../target/x86_64-apple-darwin/release/libfcitx5_vnchkey_ffi.a" ]; then \
		lipo -create -output $(TARGET_DIR)/libfcitx5_vnchkey_ffi.a \
			../target/aarch64-apple-darwin/release/libfcitx5_vnchkey_ffi.a \
			../target/x86_64-apple-darwin/release/libfcitx5_vnchkey_ffi.a; \
		echo "✅ Đã tạo lipo Universal static library: $(TARGET_DIR)/libfcitx5_vnchkey_ffi.a"; \
	else \
		cd .. && cargo build --release -p fcitx5-vnchkey-ffi; \
	fi

# 2. Đóng gói macOS .app Bundle (Universal Binary)
app: rust
	@echo "🔨 Đang đóng gói $(APP_NAME).app (Universal Binary)..."
	@mkdir -p $(MACOS_DIR)
	@mkdir -p $(RESOURCES_DIR)
	@cp -f Resources/* $(RESOURCES_DIR)/ 2>/dev/null || true
	
	@echo '<?xml version="1.0" encoding="UTF-8"?>\
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\
<plist version="1.0">\
<dict>\
    <key>CFBundleExecutable</key>\
    <string>$(APP_NAME)</string>\
    <key>CFBundleIconFile</key>\
    <string>AppIcon</string>\
    <key>CFBundleIdentifier</key>\
    <string>com.vnchkey.macos</string>\
    <key>CFBundleName</key>\
    <string>$(APP_NAME)</string>\
    <key>CFBundlePackageType</key>\
    <string>APPL</string>\
    <key>CFBundleShortVersionString</key>\
    <string>0.4.0</string>\
    <key>LSMinimumSystemVersion</key>\
    <string>11.0</string>\
    <key>LSUIElement</key>\
    <true/>\
    <key>NSHighResolutionCapable</key>\
    <true/>\
</dict>\
</plist>' > $(CONTENTS)/Info.plist

	@if swiftc -target arm64-apple-macos11.0 -version >/dev/null 2>&1; then \
		echo "🍎 Đang biên dịch Swift Universal Binary (x86_64 + arm64)..."; \
		swiftc $(SWIFT_SOURCES) -target arm64-apple-macos11.0 \
			-import-objc-header $(BRIDGING_HEADER) \
			$(TARGET_DIR)/libfcitx5_vnchkey_ffi.a \
			-o $(MACOS_DIR)/$(APP_NAME)-arm64 || true; \
		swiftc $(SWIFT_SOURCES) -target x86_64-apple-macos11.0 \
			-import-objc-header $(BRIDGING_HEADER) \
			$(TARGET_DIR)/libfcitx5_vnchkey_ffi.a \
			-o $(MACOS_DIR)/$(APP_NAME)-x86_64 || true; \
		if [ -f "$(MACOS_DIR)/$(APP_NAME)-arm64" ] && [ -f "$(MACOS_DIR)/$(APP_NAME)-x86_64" ]; then \
			lipo -create -output $(MACOS_DIR)/$(APP_NAME) \
				$(MACOS_DIR)/$(APP_NAME)-arm64 \
				$(MACOS_DIR)/$(APP_NAME)-x86_64; \
			rm -f $(MACOS_DIR)/$(APP_NAME)-arm64 $(MACOS_DIR)/$(APP_NAME)-x86_64; \
			echo "✅ Đã tạo lipo Universal executable!"; \
		else \
			swiftc $(SWIFT_SOURCES) \
				-import-objc-header $(BRIDGING_HEADER) \
				$(TARGET_DIR)/libfcitx5_vnchkey_ffi.a \
				-o $(MACOS_DIR)/$(APP_NAME); \
		fi \
	else \
		swiftc $(SWIFT_SOURCES) \
			-import-objc-header $(BRIDGING_HEADER) \
			$(TARGET_DIR)/libfcitx5_vnchkey_ffi.a \
			-o $(MACOS_DIR)/$(APP_NAME); \
	fi
	
	# Build & bundle cross-platform egui settings UI (fcitx5-vnchkey-settings)
	cd .. && cargo build --release -p fcitx5-vnchkey-settings || true
	@if [ -f "../target/release/fcitx5-vnchkey-settings" ]; then \
		cp -f ../target/release/fcitx5-vnchkey-settings $(MACOS_DIR)/fcitx5-vnchkey-settings; \
	fi
	
	# Regenerate AppIcon.icns from Resources/AppIcon.png on macOS
	@if command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1 && [ -f "Resources/AppIcon.png" ]; then \
		rm -rf /tmp/VnCharKey.iconset && mkdir -p /tmp/VnCharKey.iconset; \
		sips -z 16 16     Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_16x16.png >/dev/null; \
		sips -z 32 32     Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_16x16@2x.png >/dev/null; \
		sips -z 32 32     Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_32x32.png >/dev/null; \
		sips -z 64 64     Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_32x32@2x.png >/dev/null; \
		sips -z 128 128   Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_128x128.png >/dev/null; \
		sips -z 256 256   Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_128x128@2x.png >/dev/null; \
		sips -z 256 256   Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_256x256.png >/dev/null; \
		sips -z 512 512   Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_256x256@2x.png >/dev/null; \
		sips -z 512 512   Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_512x512.png >/dev/null; \
		sips -z 1024 1024 Resources/AppIcon.png --out /tmp/VnCharKey.iconset/icon_512x512@2x.png >/dev/null; \
		iconutil -c icns /tmp/VnCharKey.iconset -o $(RESOURCES_DIR)/AppIcon.icns; \
		rm -rf /tmp/VnCharKey.iconset; \
	fi

	# Ad-hoc code signing với identifier cố định và timestamp bảo toàn TCC Identity
	codesign --force --deep --sign - --identifier com.vnchkey.macos $(APP_BUNDLE)
	
	@echo "✅ Đã tạo xong $(APP_BUNDLE)"
	@echo "👉 Bạn có thể chạy thử: open $(APP_BUNDLE)"
	@echo "👉 Hoặc copy vào Applications: cp -r $(APP_BUNDLE) /Applications/"

# 3. Đóng gói ra file .dmg chuẩn macOS
dmg: app
	@echo "📦 Đang tạo file $(DMG_NAME)..."
	@rm -rf $(BUILD_DIR)/dmg_root $(DMG_NAME)
	@mkdir -p $(BUILD_DIR)/dmg_root
	@cp -R $(APP_BUNDLE) $(BUILD_DIR)/dmg_root/
	@ln -s /Applications $(BUILD_DIR)/dmg_root/Applications
	@for i in 1 2 3; do \
		hdiutil create -volname "$(APP_NAME)" -srcfolder $(BUILD_DIR)/dmg_root -ov -format UDZO -fs HFS+ $(DMG_NAME) && break || sleep 3; \
	done
	@test -f $(DMG_NAME)
	@rm -rf $(BUILD_DIR)/dmg_root
	@echo "🎉 Hoàn tất! File cài đặt DMG: $(DMG_NAME)"

run: app
	-killall $(APP_NAME) 2>/dev/null || true
	@if [ -d "/Applications/$(APP_NAME).app" ]; then \
		echo "🔄 Đồng bộ bản build mới vào /Applications..."; \
		cp -R $(APP_BUNDLE) /Applications/; \
		open /Applications/$(APP_NAME).app; \
	else \
		open $(APP_BUNDLE); \
	fi

clean:
	rm -rf $(BUILD_DIR)

