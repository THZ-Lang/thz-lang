plugins {
    id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}

rootProject.name = "thz-lang"

includeBuild("jvm/thz-core-jvm")
includeBuild("jvm/thz-cli-jvm")
includeBuild("jvm/thz-api-jvm")
includeBuild("jvm/thz-lsp-jvm")
includeBuild("jvm/thz-bench-jvm")
includeBuild("jvm/thz-agent-jvm")
includeBuild("jvm/thz-lang-cobol")
