# slopTranslate.app: plain swiftc, no Xcode project.
#   make            build + sign build/slopTranslate.app
#   make run        build and launch
#   make test       offline unit checks, then the headless pipeline test on generated speech (one live call)
#   make unit       offline unit checks only (stubbed network, no key, no permissions)
#   make identity   one-time: create a local self-signed signing identity in its own keychain, so macOS
#                   permissions (Accessibility, Mic...) survive rebuilds. Without it the build is signed ad-hoc.
#   SIGN_ID="name" make   sign with another identity from your login keychain
#   BUILD=build-ink make  build into another folder (same bundle id + identity, so permissions carry over)

BUILD    ?= build
APP      := $(BUILD)/slopTranslate.app
BIN      := $(APP)/Contents/MacOS/slopTranslate
SOURCES  := $(shell find Sources -name '*.swift')
PACKS    := $(shell find ../packs -name '*.md')
VOCAB    := $(BUILD)/gen/PackVocab.swift
TESTS    := $(shell find Tests -name '*.swift' 2>/dev/null)
UNIT_BIN := $(BUILD)/unit/slopUnitTests
SDK      := $(shell xcrun --sdk macosx --show-sdk-path)
TARGET   := arm64-apple-macos26.0

ENGINE_LIB := ../engine/target/release/libslopcore.a
ENGINE_H   := ../engine/include/slopcore.h
ifneq ($(and $(wildcard $(ENGINE_LIB)),$(wildcard $(ENGINE_H))),)
  ENGINE_FLAGS := -D SLOPCORE -import-objc-header Support/Bridging.h -I ../engine/include \
                  -Xlinker $(ENGINE_LIB) -Xlinker -liconv
  ENGINE_DEP   := $(ENGINE_LIB) $(ENGINE_H)
  ENGINE_NAME  := rust slopcore
else
  ENGINE_NAME  := swift fallback
endif

# Local signing keychain: its password is not a secret, it only guards a self-signed dev certificate.
SIGN_KC   := $(HOME)/Library/Keychains/sloptranslate-signing.keychain-db
SIGN_PASS := sloptranslate
ifeq ($(origin SIGN_ID),undefined)
  ifneq ($(wildcard $(SIGN_KC)),)
    SIGN_ID    := slopTranslate Local
    SIGN_FLAGS := --keychain $(SIGN_KC)
  else
    SIGN_ID := -
  endif
endif

# A Developer ID build (release) needs a secure timestamp for notarization; local builds skip the network call.
ifneq ($(findstring Developer ID,$(SIGN_ID)),)
  TIMESTAMP := --timestamp
else
  TIMESTAMP := --timestamp=none
endif

.PHONY: all resources filecheck run test unit preview clean sign identity
all: filecheck $(APP)/Contents/Info.plist resources $(BIN) sign

filecheck:
	@./scripts/check-no-protected-files.sh

$(VOCAB): $(PACKS) scripts/gen-pack-vocab.py
	@python3 -I scripts/gen-pack-vocab.py ../packs $@

$(BIN): $(SOURCES) $(VOCAB) $(ENGINE_DEP) Makefile
	@mkdir -p $(dir $@)
	@echo "swiftc ($(ENGINE_NAME) engine)"
	@xcrun swiftc -O -swift-version 5 -target $(TARGET) -sdk $(SDK) $(ENGINE_FLAGS) \
	    -module-name slopTranslate -o $@ $(SOURCES) $(VOCAB)

# Unit checks: every source except the app entry point, plus Tests/*.swift (Tests/main.swift is the runner).
$(UNIT_BIN): $(SOURCES) $(VOCAB) $(TESTS) $(ENGINE_DEP) Makefile
	@mkdir -p $(dir $@)
	@echo "swiftc unit tests ($(ENGINE_NAME) engine)"
	@xcrun swiftc -Onone -swift-version 5 -target $(TARGET) -sdk $(SDK) $(ENGINE_FLAGS) \
	    -module-name slopTranslate -o $@ $(filter-out Sources/App/main.swift,$(SOURCES)) $(VOCAB) $(TESTS)

unit: filecheck $(UNIT_BIN)
	@$(UNIT_BIN)

# Brand art (see ../brand): the app icon and the sidebar wordmark.
RESOURCES := Support/AppIcon.icns Support/wordmark.png Support/wordmark@2x.png Support/wordmark@3x.png
resources: $(RESOURCES)
	@mkdir -p $(APP)/Contents/Resources
	@cp $(RESOURCES) $(APP)/Contents/Resources/

$(APP)/Contents/Info.plist: Support/Info.plist
	@mkdir -p $(dir $@)
	@cp $< $@

sign: $(BIN)
	@if [ -n "$(SIGN_FLAGS)" ]; then security unlock-keychain -p $(SIGN_PASS) $(SIGN_KC); fi
	@codesign $(SIGN_FLAGS) --force --options runtime $(TIMESTAMP) --entitlements Support/slopTranslate.entitlements \
	    --sign "$(SIGN_ID)" $(APP) && echo "signed with: $(SIGN_ID)"

run: all
	@open $(APP)

test: all unit
	@mkdir -p $(BUILD)/test
	@say -o $(BUILD)/test/t1.aiff "uh so the jump in my game feels kinda floaty, make it feel good like celeste, it's unity 2d"
	@$(BIN) --pipeline-test $(BUILD)/test/t1.aiff

preview: all
	@rm -rf $(BUILD)/design-preview
	@$(BIN) --design-preview $(BUILD)/design-preview

identity:
	@if [ -f $(SIGN_KC) ]; then echo "already exists: $(SIGN_KC)"; exit 0; fi; \
	t=$$(mktemp -d); \
	printf '[req]\ndistinguished_name=dn\nx509_extensions=ext\nprompt=no\n[dn]\nCN=slopTranslate Local\n[ext]\nbasicConstraints=critical,CA:false\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=critical,codeSigning\n' > $$t/c.cnf; \
	openssl req -x509 -newkey rsa:2048 -keyout $$t/k.pem -out $$t/c.pem -days 3650 -nodes -config $$t/c.cnf 2>/dev/null && \
	openssl pkcs12 -export -legacy -out $$t/id.p12 -inkey $$t/k.pem -in $$t/c.pem -passout pass:x && \
	security create-keychain -p $(SIGN_PASS) $(SIGN_KC) && security set-keychain-settings $(SIGN_KC) && \
	security unlock-keychain -p $(SIGN_PASS) $(SIGN_KC) && \
	security import $$t/id.p12 -k $(SIGN_KC) -P x -T /usr/bin/codesign >/dev/null && \
	security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k $(SIGN_PASS) $(SIGN_KC) >/dev/null && \
	rm -rf $$t && echo "created signing identity in $(SIGN_KC)"

clean:
	rm -rf $(BUILD)
