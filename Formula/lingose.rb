require "json"

class Lingose < Formula
  desc "Offline English word queries and plain-text IPS annotation"
  homepage "https://lingose.com/"
  version "1.1.0"
  license "CC-BY-4.0"

  depends_on :macos

  on_macos do
    on_arm do
      url "https://github.com/englishword/lingose-rust/releases/download/v1.1.0/lingose-v1.1.0-macos-aarch64.tar.gz"
      sha256 "f9e6464a4ff8240189fcdbbd5b7813a9750d33b518241546440237f7c750de2a"
    end
    on_intel do
      url "https://github.com/englishword/lingose-rust/releases/download/v1.1.0/lingose-v1.1.0-macos-x86_64.tar.gz"
      sha256 "b405a9b68a72b2d63e9587d425b4877fd349d182610793a360c2ae7ffa595ddb"
    end
  end

  livecheck do
    url "https://github.com/englishword/lingose-rust"
    strategy :github_latest
  end

  def install
    bin.install "lingose"
    # Preserve the complete set of redistribution notices and audit metadata.
    pkgshare.install "LICENSE", "SOURCES.md", "README.md", "manifest.json", "sources", "licenses"
  end

  def caveats
    <<~EOS
      These upstream binaries were validated on macOS 15.8.3.
      Developer ID signing, notarization and browser Gatekeeper acceptance are not provided.
      Third-party licenses and notices: #{pkgshare}/SOURCES.md
    EOS
  end

  test do
    assert_equal "lingose 1.1.0\n", shell_output("#{bin}/lingose --version")
    expected = { "word" => "apple", "ipa" => ["æpəl"], "ips" => ["apple"],
                 "ism" => "app-le", "ipsm" => ["app-le"], "root_lemma" => "ap" }
    assert_equal expected, JSON.parse(shell_output("#{bin}/lingose word apple --json"))
    text = "Abandon the book.\n"
    output = pipe_output("#{bin}/lingose annotate --json", text, 0)
    assert_equal({ "text" => text, "annotate" => "Åbando\u030An \u1E6Bhe\u030A book.\n" }, JSON.parse(output))
  end
end
