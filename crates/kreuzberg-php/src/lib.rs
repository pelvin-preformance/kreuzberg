#![allow(dead_code, unused_imports, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::let_unit_value,
    clippy::needless_borrow,
    clippy::map_identity,
    clippy::just_underscores_and_digits
)]

use ext_php_rs::prelude::*;
use std::collections::HashMap;
use std::ops::Deref;
use std::ops::DerefMut;
use std::sync::Arc;

static WORKER_RUNTIME: std::sync::LazyLock<tokio::runtime::Runtime> = std::sync::LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create Tokio runtime")
});

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\AccelerationConfig")]
pub struct AccelerationConfig {
    /// Execution provider to use for ONNX inference.
    #[php(prop, name = "provider")]
    pub provider: String,
    /// GPU device ID (for CUDA/TensorRT). Ignored for CPU/CoreML/Auto.
    #[php(prop, name = "device_id")]
    pub device_id: u32,
}

#[php_impl]
impl AccelerationConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ContentFilterConfig")]
pub struct ContentFilterConfig {
    /// Include running headers in extraction output.
    ///
    /// - PDF: Disables top-margin furniture stripping and prevents the layout
    ///   model from treating `PageHeader`-classified regions as furniture.
    /// - DOCX: Includes document headers in text output.
    /// - RTF/ODT: Headers already included; this is a no-op when true.
    /// - HTML/EPUB: Keeps `<header>` element content.
    ///
    /// Default: `false` (headers are stripped or excluded).
    #[php(prop, name = "include_headers")]
    pub include_headers: bool,
    /// Include running footers in extraction output.
    ///
    /// - PDF: Disables bottom-margin furniture stripping and prevents the layout
    ///   model from treating `PageFooter`-classified regions as furniture.
    /// - DOCX: Includes document footers in text output.
    /// - RTF/ODT: Footers already included; this is a no-op when true.
    /// - HTML/EPUB: Keeps `<footer>` element content.
    ///
    /// Default: `false` (footers are stripped or excluded).
    #[php(prop, name = "include_footers")]
    pub include_footers: bool,
    /// Enable the heuristic cross-page repeating text detector.
    ///
    /// When `true` (default), text that repeats verbatim across a supermajority
    /// of pages is classified as furniture and stripped.  Disable this if brand
    /// names or repeated headings are being incorrectly removed by the heuristic.
    ///
    /// Note: when a layout-detection model is active, the model may independently
    /// classify page-header / page-footer regions as furniture on a per-page basis.
    /// To preserve those regions, set `include_headers = true` and/or
    /// `include_footers = true` in addition to disabling this flag.
    ///
    /// Primarily affects PDF extraction.
    ///
    /// Default: `true`.
    #[php(prop, name = "strip_repeating_text")]
    pub strip_repeating_text: bool,
    /// Include watermark text in extraction output.
    ///
    /// - PDF: Keeps watermark artifacts and arXiv identifiers.
    /// - Other formats: No effect currently.
    ///
    /// Default: `false` (watermarks are stripped).
    #[php(prop, name = "include_watermarks")]
    pub include_watermarks: bool,
}

#[php_impl]
impl ContentFilterConfig {
    pub fn __construct(
        include_headers: Option<bool>,
        include_footers: Option<bool>,
        strip_repeating_text: Option<bool>,
        include_watermarks: Option<bool>,
    ) -> Self {
        Self {
            include_headers: include_headers.unwrap_or(false),
            include_footers: include_footers.unwrap_or(false),
            strip_repeating_text: strip_repeating_text.unwrap_or(true),
            include_watermarks: include_watermarks.unwrap_or(false),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> ContentFilterConfig {
        kreuzberg::ContentFilterConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmailConfig")]
pub struct EmailConfig {
    /// Windows codepage number to use when an MSG file contains no codepage property.
    /// Defaults to `None`, which falls back to windows-1252.
    ///
    /// If an unrecognized or invalid codepage number is supplied (including 0),
    /// the behavior silently falls back to windows-1252 — the same as when the
    /// MSG file itself contains an unrecognized codepage. No error or warning is
    /// emitted. Users should verify output when supplying unusual values.
    ///
    /// Common values:
    /// - 1250: Central European (Polish, Czech, Hungarian, etc.)
    /// - 1251: Cyrillic (Russian, Ukrainian, Bulgarian, etc.)
    /// - 1252: Western European (default)
    /// - 1253: Greek
    /// - 1254: Turkish
    /// - 1255: Hebrew
    /// - 1256: Arabic
    /// - 932:  Japanese (Shift-JIS)
    /// - 936:  Simplified Chinese (GBK)
    #[php(prop, name = "msg_fallback_codepage")]
    pub msg_fallback_codepage: Option<u32>,
}

#[php_impl]
impl EmailConfig {
    pub fn __construct(msg_fallback_codepage: Option<u32>) -> Self {
        Self { msg_fallback_codepage }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractionConfig")]
pub struct ExtractionConfig {
    /// Enable caching of extraction results
    #[php(prop, name = "use_cache")]
    pub use_cache: bool,
    /// Enable quality post-processing
    #[php(prop, name = "enable_quality_processing")]
    pub enable_quality_processing: bool,
    /// OCR configuration (None = OCR disabled)
    pub ocr: Option<OcrConfig>,
    /// Force OCR even for searchable PDFs
    #[php(prop, name = "force_ocr")]
    pub force_ocr: bool,
    /// Force OCR on specific pages only (1-indexed page numbers, must be >= 1).
    ///
    /// When set, only the listed pages are OCR'd regardless of text layer quality.
    /// Unlisted pages use native text extraction. Ignored when `force_ocr` is `true`.
    /// Only applies to PDF documents. Duplicates are automatically deduplicated.
    /// An `ocr` config is recommended for backend/language selection; defaults are used if absent.
    #[php(prop, name = "force_ocr_pages")]
    pub force_ocr_pages: Option<Vec<i64>>,
    /// Disable OCR entirely, even for images.
    ///
    /// When `true`, OCR is skipped for all document types. Images return metadata
    /// only (dimensions, format, EXIF) without text extraction. PDFs use only
    /// native text extraction without OCR fallback.
    ///
    /// Cannot be `true` simultaneously with `force_ocr`.
    ///
    /// *Added in v4.7.0.*
    #[php(prop, name = "disable_ocr")]
    pub disable_ocr: bool,
    /// Text chunking configuration (None = chunking disabled)
    pub chunking: Option<ChunkingConfig>,
    /// Content filtering configuration (None = use extractor defaults).
    ///
    /// Controls whether document "furniture" (headers, footers, watermarks,
    /// repeating text) is included in or stripped from extraction results.
    /// See [`ContentFilterConfig`] for per-field documentation.
    pub content_filter: Option<ContentFilterConfig>,
    /// Image extraction configuration (None = no image extraction)
    pub images: Option<ImageExtractionConfig>,
    /// PDF-specific options (None = use defaults)
    pub pdf_options: Option<PdfConfig>,
    /// Token reduction configuration (None = no token reduction)
    pub token_reduction: Option<TokenReductionOptions>,
    /// Language detection configuration (None = no language detection)
    pub language_detection: Option<LanguageDetectionConfig>,
    /// Page extraction configuration (None = no page tracking)
    pub pages: Option<PageConfig>,
    /// Post-processor configuration (None = use defaults)
    pub postprocessor: Option<PostProcessorConfig>,
    /// HTML to Markdown conversion options (None = use defaults)
    ///
    /// Configure how HTML documents are converted to Markdown, including heading styles,
    /// list formatting, code block styles, and preprocessing options.
    #[php(prop, name = "html_options")]
    pub html_options: Option<String>,
    /// Styled HTML output configuration.
    ///
    /// When set alongside `output_format = OutputFormat::Html`, the extraction
    /// pipeline uses [`StyledHtmlRenderer`](crate::rendering::StyledHtmlRenderer)
    /// which emits stable `kb-*` CSS class hooks on every structural element
    /// and optionally embeds theme CSS or user-supplied CSS in a `<style>` block.
    ///
    /// When `None`, the existing plain comrak-based HTML renderer is used.
    pub html_output: Option<HtmlOutputConfig>,
    /// Default per-file timeout in seconds for batch extraction.
    ///
    /// When set, each file in a batch will be canceled after this duration
    /// unless overridden by [`FileExtractionConfig::timeout_secs`].
    /// `None` means no timeout (unbounded extraction time).
    #[php(prop, name = "extraction_timeout_secs")]
    pub extraction_timeout_secs: Option<i64>,
    /// Maximum concurrent extractions in batch operations (None = (num_cpus × 1.5).ceil()).
    ///
    /// Limits parallelism to prevent resource exhaustion when processing
    /// large batches. Defaults to (num_cpus × 1.5).ceil() when not set.
    #[php(prop, name = "max_concurrent_extractions")]
    pub max_concurrent_extractions: Option<i64>,
    /// Result structure format
    ///
    /// Controls whether results are returned in unified format (default) with all
    /// content in the `content` field, or element-based format with semantic
    /// elements (for Unstructured-compatible output).
    #[php(prop, name = "result_format")]
    pub result_format: String,
    /// Security limits for archive extraction.
    ///
    /// Controls maximum archive size, compression ratio, file count, and other
    /// security thresholds to prevent decompression bomb attacks.
    /// When `None`, default limits are used (500MB archive, 100:1 ratio, 10K files).
    #[php(prop, name = "security_limits")]
    pub security_limits: Option<String>,
    /// Content text format (default: Plain).
    ///
    /// Controls the format of the extracted content:
    /// - `Plain`: Raw extracted text (default)
    /// - `Markdown`: Markdown formatted output
    /// - `Djot`: Djot markup format (requires djot feature)
    /// - `Html`: HTML formatted output
    ///
    /// When set to a structured format, extraction results will include
    /// formatted output. The `formatted_content` field may be populated
    /// when format conversion is applied.
    #[php(prop, name = "output_format")]
    pub output_format: String,
    /// Layout detection configuration (None = layout detection disabled).
    ///
    /// When set, PDF pages and images are analyzed for document structure
    /// (headings, code, formulas, tables, figures, etc.) using RT-DETR models
    /// via ONNX Runtime. For PDFs, layout hints override paragraph classification
    /// in the markdown pipeline. For images, per-region OCR is performed with
    /// markdown formatting based on detected layout classes.
    /// Requires the `layout-detection` feature.
    pub layout: Option<LayoutDetectionConfig>,
    /// Enable structured document tree output.
    ///
    /// When true, populates the `document` field on `ExtractionResult` with a
    /// hierarchical `DocumentStructure` containing heading-driven section nesting,
    /// table grids, content layer classification, and inline annotations.
    ///
    /// Independent of `result_format` — can be combined with Unified or ElementBased.
    #[php(prop, name = "include_document_structure")]
    pub include_document_structure: bool,
    /// Hardware acceleration configuration for ONNX Runtime models.
    ///
    /// Controls execution provider selection for layout detection and embedding
    /// models. When `None`, uses platform defaults (CoreML on macOS, CUDA on
    /// Linux, CPU on Windows).
    pub acceleration: Option<AccelerationConfig>,
    /// Cache namespace for tenant isolation.
    ///
    /// When set, cache entries are stored under `{cache_dir}/{namespace}/`.
    /// Must be alphanumeric, hyphens, or underscores only (max 64 chars).
    /// Different namespaces have isolated cache spaces on the same filesystem.
    #[php(prop, name = "cache_namespace")]
    pub cache_namespace: Option<String>,
    /// Per-request cache TTL in seconds.
    ///
    /// Overrides the global `max_age_days` for this specific extraction.
    /// When `0`, caching is completely skipped (no read or write).
    /// When `None`, the global TTL applies.
    #[php(prop, name = "cache_ttl_secs")]
    pub cache_ttl_secs: Option<i64>,
    /// Email extraction configuration (None = use defaults).
    ///
    /// Currently supports configuring the fallback codepage for MSG files
    /// that do not specify one. See [`crate::core::config::EmailConfig`] for details.
    pub email: Option<EmailConfig>,
    /// Concurrency limits for constrained environments (None = use defaults).
    ///
    /// Controls Rayon thread pool size, ONNX Runtime intra-op threads, and
    /// (when `max_concurrent_extractions` is unset) the batch concurrency
    /// semaphore. See [`crate::core::config::ConcurrencyConfig`] for details.
    #[php(prop, name = "concurrency")]
    pub concurrency: Option<String>,
    /// Maximum recursion depth for archive extraction (default: 3).
    /// Set to 0 to disable recursive extraction (legacy behavior).
    #[php(prop, name = "max_archive_depth")]
    pub max_archive_depth: i64,
    /// Tree-sitter language pack configuration (None = tree-sitter disabled).
    ///
    /// When set, enables code file extraction using tree-sitter parsers.
    /// Controls grammar download behavior and code analysis options.
    pub tree_sitter: Option<TreeSitterConfig>,
    /// Structured extraction via LLM (None = disabled).
    ///
    /// When set, the extracted document content is sent to an LLM with the
    /// provided JSON schema. The structured response is stored in
    /// `ExtractionResult::structured_output`.
    pub structured_extraction: Option<StructuredExtractionConfig>,
    /// Cancellation token for this extraction (None = no external cancellation).
    ///
    /// Pass a [`CancellationToken`] clone here and call [`CancellationToken::cancel`]
    /// from another thread / task to abort the extraction in progress. The extractor
    /// checks the token at safe checkpoints (before lock acquisition, between pages,
    /// between batch items) and returns [`KreuzbergError::Cancelled`] when set.
    ///
    /// The field is excluded from serialization because `CancellationToken` is a
    /// runtime handle, not a configuration value.
    #[php(prop, name = "cancel_token")]
    pub cancel_token: Option<String>,
}

#[php_impl]
impl ExtractionConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_ocr(&self) -> Option<OcrConfig> {
        self.ocr.clone()
    }

    #[php(getter)]
    pub fn get_chunking(&self) -> Option<ChunkingConfig> {
        self.chunking.clone()
    }

    #[php(getter)]
    pub fn get_content_filter(&self) -> Option<ContentFilterConfig> {
        self.content_filter.clone()
    }

    #[php(getter)]
    pub fn get_images(&self) -> Option<ImageExtractionConfig> {
        self.images.clone()
    }

    #[php(getter)]
    pub fn get_pdf_options(&self) -> Option<PdfConfig> {
        self.pdf_options.clone()
    }

    #[php(getter)]
    pub fn get_token_reduction(&self) -> Option<TokenReductionOptions> {
        self.token_reduction.clone()
    }

    #[php(getter)]
    pub fn get_language_detection(&self) -> Option<LanguageDetectionConfig> {
        self.language_detection.clone()
    }

    #[php(getter)]
    pub fn get_pages(&self) -> Option<PageConfig> {
        self.pages.clone()
    }

    #[php(getter)]
    pub fn get_postprocessor(&self) -> Option<PostProcessorConfig> {
        self.postprocessor.clone()
    }

    #[php(getter)]
    pub fn get_html_output(&self) -> Option<HtmlOutputConfig> {
        self.html_output.clone()
    }

    #[php(getter)]
    pub fn get_layout(&self) -> Option<LayoutDetectionConfig> {
        self.layout.clone()
    }

    #[php(getter)]
    pub fn get_acceleration(&self) -> Option<AccelerationConfig> {
        self.acceleration.clone()
    }

    #[php(getter)]
    pub fn get_email(&self) -> Option<EmailConfig> {
        self.email.clone()
    }

    #[php(getter)]
    pub fn get_tree_sitter(&self) -> Option<TreeSitterConfig> {
        self.tree_sitter.clone()
    }

    #[php(getter)]
    pub fn get_structured_extraction(&self) -> Option<StructuredExtractionConfig> {
        self.structured_extraction.clone()
    }

    pub fn with_file_overrides(&self, overrides: &FileExtractionConfig) -> ExtractionConfig {
        panic!("alef: with_file_overrides not auto-delegatable")
    }

    pub fn normalized(&self) -> ExtractionConfig {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::ExtractionConfig {
            use_cache: self.use_cache,
            enable_quality_processing: self.enable_quality_processing,
            ocr: self.ocr.clone().map(Into::into),
            force_ocr: self.force_ocr,
            force_ocr_pages: self
                .force_ocr_pages
                .clone()
                .map(|v| v.into_iter().map(|x| x as usize).collect()),
            disable_ocr: self.disable_ocr,
            chunking: self.chunking.clone().map(Into::into),
            content_filter: self.content_filter.clone().map(Into::into),
            images: self.images.clone().map(Into::into),
            pdf_options: self.pdf_options.clone().map(Into::into),
            token_reduction: self.token_reduction.clone().map(Into::into),
            language_detection: self.language_detection.clone().map(Into::into),
            pages: self.pages.clone().map(Into::into),
            postprocessor: self.postprocessor.clone().map(Into::into),
            html_options: Default::default(),
            html_output: self.html_output.clone().map(Into::into),
            extraction_timeout_secs: self.extraction_timeout_secs.map(|v| v as u64),
            max_concurrent_extractions: self.max_concurrent_extractions.map(|v| v as usize),
            result_format: Default::default(),
            security_limits: Default::default(),
            output_format: Default::default(),
            layout: self.layout.clone().map(Into::into),
            include_document_structure: self.include_document_structure,
            acceleration: self.acceleration.clone().map(Into::into),
            cache_namespace: self.cache_namespace.clone(),
            cache_ttl_secs: self.cache_ttl_secs.map(|v| v as u64),
            email: self.email.clone().map(Into::into),
            concurrency: Default::default(),
            max_archive_depth: self.max_archive_depth as usize,
            tree_sitter: self.tree_sitter.clone().map(Into::into),
            structured_extraction: self.structured_extraction.clone().map(Into::into),
            cancel_token: Default::default(),
            ..Default::default()
        };
        core_self.normalized().into_owned().into()
    }

    pub fn validate(&self) -> PhpResult<()> {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::ExtractionConfig {
            use_cache: self.use_cache,
            enable_quality_processing: self.enable_quality_processing,
            ocr: self.ocr.clone().map(Into::into),
            force_ocr: self.force_ocr,
            force_ocr_pages: self
                .force_ocr_pages
                .clone()
                .map(|v| v.into_iter().map(|x| x as usize).collect()),
            disable_ocr: self.disable_ocr,
            chunking: self.chunking.clone().map(Into::into),
            content_filter: self.content_filter.clone().map(Into::into),
            images: self.images.clone().map(Into::into),
            pdf_options: self.pdf_options.clone().map(Into::into),
            token_reduction: self.token_reduction.clone().map(Into::into),
            language_detection: self.language_detection.clone().map(Into::into),
            pages: self.pages.clone().map(Into::into),
            postprocessor: self.postprocessor.clone().map(Into::into),
            html_options: Default::default(),
            html_output: self.html_output.clone().map(Into::into),
            extraction_timeout_secs: self.extraction_timeout_secs.map(|v| v as u64),
            max_concurrent_extractions: self.max_concurrent_extractions.map(|v| v as usize),
            result_format: Default::default(),
            security_limits: Default::default(),
            output_format: Default::default(),
            layout: self.layout.clone().map(Into::into),
            include_document_structure: self.include_document_structure,
            acceleration: self.acceleration.clone().map(Into::into),
            cache_namespace: self.cache_namespace.clone(),
            cache_ttl_secs: self.cache_ttl_secs.map(|v| v as u64),
            email: self.email.clone().map(Into::into),
            concurrency: Default::default(),
            max_archive_depth: self.max_archive_depth as usize,
            tree_sitter: self.tree_sitter.clone().map(Into::into),
            structured_extraction: self.structured_extraction.clone().map(Into::into),
            cancel_token: Default::default(),
            ..Default::default()
        };
        let result = core_self
            .validate()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn effective_disable_ocr(&self) -> bool {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::ExtractionConfig {
            use_cache: self.use_cache,
            enable_quality_processing: self.enable_quality_processing,
            ocr: self.ocr.clone().map(Into::into),
            force_ocr: self.force_ocr,
            force_ocr_pages: self
                .force_ocr_pages
                .clone()
                .map(|v| v.into_iter().map(|x| x as usize).collect()),
            disable_ocr: self.disable_ocr,
            chunking: self.chunking.clone().map(Into::into),
            content_filter: self.content_filter.clone().map(Into::into),
            images: self.images.clone().map(Into::into),
            pdf_options: self.pdf_options.clone().map(Into::into),
            token_reduction: self.token_reduction.clone().map(Into::into),
            language_detection: self.language_detection.clone().map(Into::into),
            pages: self.pages.clone().map(Into::into),
            postprocessor: self.postprocessor.clone().map(Into::into),
            html_options: Default::default(),
            html_output: self.html_output.clone().map(Into::into),
            extraction_timeout_secs: self.extraction_timeout_secs.map(|v| v as u64),
            max_concurrent_extractions: self.max_concurrent_extractions.map(|v| v as usize),
            result_format: Default::default(),
            security_limits: Default::default(),
            output_format: Default::default(),
            layout: self.layout.clone().map(Into::into),
            include_document_structure: self.include_document_structure,
            acceleration: self.acceleration.clone().map(Into::into),
            cache_namespace: self.cache_namespace.clone(),
            cache_ttl_secs: self.cache_ttl_secs.map(|v| v as u64),
            email: self.email.clone().map(Into::into),
            concurrency: Default::default(),
            max_archive_depth: self.max_archive_depth as usize,
            tree_sitter: self.tree_sitter.clone().map(Into::into),
            structured_extraction: self.structured_extraction.clone().map(Into::into),
            cancel_token: Default::default(),
            ..Default::default()
        };
        core_self.effective_disable_ocr()
    }

    pub fn needs_image_processing(&self) -> bool {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::ExtractionConfig {
            use_cache: self.use_cache,
            enable_quality_processing: self.enable_quality_processing,
            ocr: self.ocr.clone().map(Into::into),
            force_ocr: self.force_ocr,
            force_ocr_pages: self
                .force_ocr_pages
                .clone()
                .map(|v| v.into_iter().map(|x| x as usize).collect()),
            disable_ocr: self.disable_ocr,
            chunking: self.chunking.clone().map(Into::into),
            content_filter: self.content_filter.clone().map(Into::into),
            images: self.images.clone().map(Into::into),
            pdf_options: self.pdf_options.clone().map(Into::into),
            token_reduction: self.token_reduction.clone().map(Into::into),
            language_detection: self.language_detection.clone().map(Into::into),
            pages: self.pages.clone().map(Into::into),
            postprocessor: self.postprocessor.clone().map(Into::into),
            html_options: Default::default(),
            html_output: self.html_output.clone().map(Into::into),
            extraction_timeout_secs: self.extraction_timeout_secs.map(|v| v as u64),
            max_concurrent_extractions: self.max_concurrent_extractions.map(|v| v as usize),
            result_format: Default::default(),
            security_limits: Default::default(),
            output_format: Default::default(),
            layout: self.layout.clone().map(Into::into),
            include_document_structure: self.include_document_structure,
            acceleration: self.acceleration.clone().map(Into::into),
            cache_namespace: self.cache_namespace.clone(),
            cache_ttl_secs: self.cache_ttl_secs.map(|v| v as u64),
            email: self.email.clone().map(Into::into),
            concurrency: Default::default(),
            max_archive_depth: self.max_archive_depth as usize,
            tree_sitter: self.tree_sitter.clone().map(Into::into),
            structured_extraction: self.structured_extraction.clone().map(Into::into),
            cancel_token: Default::default(),
            ..Default::default()
        };
        core_self.needs_image_processing()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> ExtractionConfig {
        kreuzberg::ExtractionConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\FileExtractionConfig")]
pub struct FileExtractionConfig {
    /// Override quality post-processing for this file.
    #[php(prop, name = "enable_quality_processing")]
    pub enable_quality_processing: Option<bool>,
    /// Override OCR configuration for this file (None in the Option = use batch default).
    pub ocr: Option<OcrConfig>,
    /// Override force OCR for this file.
    #[php(prop, name = "force_ocr")]
    pub force_ocr: Option<bool>,
    /// Override force OCR pages for this file (1-indexed page numbers).
    #[php(prop, name = "force_ocr_pages")]
    pub force_ocr_pages: Option<Vec<i64>>,
    /// Override disable OCR for this file.
    #[php(prop, name = "disable_ocr")]
    pub disable_ocr: Option<bool>,
    /// Override chunking configuration for this file.
    pub chunking: Option<ChunkingConfig>,
    /// Override content filtering configuration for this file.
    pub content_filter: Option<ContentFilterConfig>,
    /// Override image extraction configuration for this file.
    pub images: Option<ImageExtractionConfig>,
    /// Override PDF options for this file.
    pub pdf_options: Option<PdfConfig>,
    /// Override token reduction for this file.
    pub token_reduction: Option<TokenReductionOptions>,
    /// Override language detection for this file.
    pub language_detection: Option<LanguageDetectionConfig>,
    /// Override page extraction for this file.
    pub pages: Option<PageConfig>,
    /// Override post-processor for this file.
    pub postprocessor: Option<PostProcessorConfig>,
    /// Override HTML conversion options for this file.
    #[php(prop, name = "html_options")]
    pub html_options: Option<String>,
    /// Override result format for this file.
    #[php(prop, name = "result_format")]
    pub result_format: Option<String>,
    /// Override output content format for this file.
    #[php(prop, name = "output_format")]
    pub output_format: Option<String>,
    /// Override document structure output for this file.
    #[php(prop, name = "include_document_structure")]
    pub include_document_structure: Option<bool>,
    /// Override layout detection for this file.
    pub layout: Option<LayoutDetectionConfig>,
    /// Override per-file extraction timeout in seconds.
    ///
    /// When set, the extraction for this file will be canceled after the
    /// specified duration. A timed-out file produces an error result without
    /// affecting other files in the batch.
    #[php(prop, name = "timeout_secs")]
    pub timeout_secs: Option<i64>,
    /// Override tree-sitter configuration for this file.
    pub tree_sitter: Option<TreeSitterConfig>,
    /// Override structured extraction configuration for this file.
    ///
    /// When set, enables LLM-based structured extraction with a JSON schema
    /// for this specific file. The extracted content is sent to a VLM/LLM
    /// and the response is parsed according to the provided schema.
    pub structured_extraction: Option<StructuredExtractionConfig>,
}

#[php_impl]
impl FileExtractionConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_ocr(&self) -> Option<OcrConfig> {
        self.ocr.clone()
    }

    #[php(getter)]
    pub fn get_chunking(&self) -> Option<ChunkingConfig> {
        self.chunking.clone()
    }

    #[php(getter)]
    pub fn get_content_filter(&self) -> Option<ContentFilterConfig> {
        self.content_filter.clone()
    }

    #[php(getter)]
    pub fn get_images(&self) -> Option<ImageExtractionConfig> {
        self.images.clone()
    }

    #[php(getter)]
    pub fn get_pdf_options(&self) -> Option<PdfConfig> {
        self.pdf_options.clone()
    }

    #[php(getter)]
    pub fn get_token_reduction(&self) -> Option<TokenReductionOptions> {
        self.token_reduction.clone()
    }

    #[php(getter)]
    pub fn get_language_detection(&self) -> Option<LanguageDetectionConfig> {
        self.language_detection.clone()
    }

    #[php(getter)]
    pub fn get_pages(&self) -> Option<PageConfig> {
        self.pages.clone()
    }

    #[php(getter)]
    pub fn get_postprocessor(&self) -> Option<PostProcessorConfig> {
        self.postprocessor.clone()
    }

    #[php(getter)]
    pub fn get_layout(&self) -> Option<LayoutDetectionConfig> {
        self.layout.clone()
    }

    #[php(getter)]
    pub fn get_tree_sitter(&self) -> Option<TreeSitterConfig> {
        self.tree_sitter.clone()
    }

    #[php(getter)]
    pub fn get_structured_extraction(&self) -> Option<StructuredExtractionConfig> {
        self.structured_extraction.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ImageExtractionConfig")]
#[allow(clippy::similar_names)]
pub struct ImageExtractionConfig {
    /// Extract images from documents
    #[php(prop, name = "extract_images")]
    pub extract_images: bool,
    /// Target DPI for image normalization
    #[php(prop, name = "target_dpi")]
    pub target_dpi: i32,
    /// Maximum dimension for images (width or height)
    #[php(prop, name = "max_image_dimension")]
    pub max_image_dimension: i32,
    /// Whether to inject image reference placeholders into markdown output.
    /// When `true` (default), image references like `![Image 1](embedded:p1_i0)`
    /// are appended to the markdown. Set to `false` to extract images as data
    /// without polluting the markdown output.
    #[php(prop, name = "inject_placeholders")]
    pub inject_placeholders: bool,
    /// Automatically adjust DPI based on image content
    #[php(prop, name = "auto_adjust_dpi")]
    pub auto_adjust_dpi: bool,
    /// Minimum DPI threshold
    #[php(prop, name = "min_dpi")]
    pub min_dpi: i32,
    /// Maximum DPI threshold
    #[php(prop, name = "max_dpi")]
    pub max_dpi: i32,
}

#[php_impl]
impl ImageExtractionConfig {
    pub fn __construct(
        extract_images: Option<bool>,
        target_dpi: Option<i32>,
        max_image_dimension: Option<i32>,
        inject_placeholders: Option<bool>,
        auto_adjust_dpi: Option<bool>,
        min_dpi: Option<i32>,
        max_dpi: Option<i32>,
    ) -> Self {
        Self {
            extract_images: extract_images.unwrap_or_default(),
            target_dpi: target_dpi.unwrap_or_default(),
            max_image_dimension: max_image_dimension.unwrap_or_default(),
            inject_placeholders: inject_placeholders.unwrap_or_default(),
            auto_adjust_dpi: auto_adjust_dpi.unwrap_or_default(),
            min_dpi: min_dpi.unwrap_or_default(),
            max_dpi: max_dpi.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TokenReductionOptions")]
pub struct TokenReductionOptions {
    /// Reduction mode: "off", "light", "moderate", "aggressive", "maximum"
    #[php(prop, name = "mode")]
    pub mode: String,
    /// Preserve important words (capitalized, technical terms)
    #[php(prop, name = "preserve_important_words")]
    pub preserve_important_words: bool,
}

#[php_impl]
impl TokenReductionOptions {
    pub fn __construct(mode: String, preserve_important_words: bool) -> Self {
        Self {
            mode,
            preserve_important_words,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\LanguageDetectionConfig")]
pub struct LanguageDetectionConfig {
    /// Enable language detection
    #[php(prop, name = "enabled")]
    pub enabled: bool,
    /// Minimum confidence threshold (0.0-1.0)
    #[php(prop, name = "min_confidence")]
    pub min_confidence: f64,
    /// Detect multiple languages in the document
    #[php(prop, name = "detect_multiple")]
    pub detect_multiple: bool,
}

#[php_impl]
impl LanguageDetectionConfig {
    pub fn __construct(enabled: bool, min_confidence: f64, detect_multiple: bool) -> Self {
        Self {
            enabled,
            min_confidence,
            detect_multiple,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HtmlOutputConfig")]
pub struct HtmlOutputConfig {
    /// Inline CSS string injected into the output after the theme stylesheet.
    /// Concatenated after `css_file` content when both are set.
    #[php(prop, name = "css")]
    pub css: Option<String>,
    /// Path to a CSS file loaded once at renderer construction time.
    /// Concatenated before `css` when both are set.
    #[php(prop, name = "css_file")]
    pub css_file: Option<String>,
    /// Built-in colour/typography theme. Default: [`HtmlTheme::Unstyled`].
    #[php(prop, name = "theme")]
    pub theme: String,
    /// CSS class prefix applied to every emitted class name.
    ///
    /// Default: `"kb-"`. Change this if your host application already uses
    /// classes that start with `kb-`.
    #[php(prop, name = "class_prefix")]
    pub class_prefix: String,
    /// When `true` (default), write the resolved CSS into a `<style>` block
    /// immediately after the opening `<div class="{prefix}doc">`.
    ///
    /// Set to `false` to emit only the structural markup and wire up your
    /// own stylesheet targeting the `kb-*` class names.
    #[php(prop, name = "embed_css")]
    pub embed_css: bool,
}

#[php_impl]
impl HtmlOutputConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> HtmlOutputConfig {
        kreuzberg::HtmlOutputConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\LayoutDetectionConfig")]
pub struct LayoutDetectionConfig {
    /// Confidence threshold override (None = use model default).
    #[php(prop, name = "confidence_threshold")]
    pub confidence_threshold: Option<f32>,
    /// Whether to apply postprocessing heuristics (default: true).
    #[php(prop, name = "apply_heuristics")]
    pub apply_heuristics: bool,
    /// Table structure recognition model.
    ///
    /// Controls which model is used for table cell detection within layout-detected
    /// table regions. Defaults to [`TableModel::Tatr`].
    #[php(prop, name = "table_model")]
    pub table_model: String,
    /// Hardware acceleration for ONNX models (layout detection + table structure).
    ///
    /// When set, controls which execution provider (CPU, CUDA, CoreML, TensorRT)
    /// is used for inference. Defaults to `None` (auto-select per platform).
    pub acceleration: Option<AccelerationConfig>,
}

#[php_impl]
impl LayoutDetectionConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_acceleration(&self) -> Option<AccelerationConfig> {
        self.acceleration.clone()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> LayoutDetectionConfig {
        kreuzberg::LayoutDetectionConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\LlmConfig")]
pub struct LlmConfig {
    /// Provider/model string using liter-llm routing format.
    ///
    /// Examples: `"openai/gpt-4o"`, `"anthropic/claude-sonnet-4-20250514"`,
    /// `"groq/llama-3.1-70b-versatile"`.
    #[php(prop, name = "model")]
    pub model: String,
    /// API key for the provider. When `None`, liter-llm falls back to
    /// the provider's standard environment variable (e.g., `OPENAI_API_KEY`).
    #[php(prop, name = "api_key")]
    pub api_key: Option<String>,
    /// Custom base URL override for the provider endpoint.
    #[php(prop, name = "base_url")]
    pub base_url: Option<String>,
    /// Request timeout in seconds (default: 60).
    #[php(prop, name = "timeout_secs")]
    pub timeout_secs: Option<i64>,
    /// Maximum retry attempts (default: 3).
    #[php(prop, name = "max_retries")]
    pub max_retries: Option<u32>,
    /// Sampling temperature for generation tasks.
    #[php(prop, name = "temperature")]
    pub temperature: Option<f64>,
    /// Maximum tokens to generate.
    #[php(prop, name = "max_tokens")]
    pub max_tokens: Option<i64>,
}

#[php_impl]
impl LlmConfig {
    pub fn __construct(
        model: Option<String>,
        api_key: Option<String>,
        base_url: Option<String>,
        timeout_secs: Option<i64>,
        max_retries: Option<u32>,
        temperature: Option<f64>,
        max_tokens: Option<i64>,
    ) -> Self {
        Self {
            model: model.unwrap_or_default(),
            api_key,
            base_url,
            timeout_secs,
            max_retries,
            temperature,
            max_tokens,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\StructuredExtractionConfig")]
pub struct StructuredExtractionConfig {
    /// JSON Schema defining the desired output structure.
    pub schema: String,
    /// Schema name passed to the LLM's structured output mode.
    #[php(prop, name = "schema_name")]
    pub schema_name: String,
    /// Optional schema description for the LLM.
    #[php(prop, name = "schema_description")]
    pub schema_description: Option<String>,
    /// Enable strict mode — output must exactly match the schema.
    #[php(prop, name = "strict")]
    pub strict: bool,
    /// Custom Jinja2 extraction prompt template. When `None`, a default template is used.
    ///
    /// Available template variables:
    /// - `{{ content }}` — The extracted document text.
    /// - `{{ schema }}` — The JSON schema as a formatted string.
    /// - `{{ schema_name }}` — The schema name.
    /// - `{{ schema_description }}` — The schema description (may be empty).
    #[php(prop, name = "prompt")]
    pub prompt: Option<String>,
    /// LLM configuration for the extraction.
    pub llm: LlmConfig,
}

#[php_impl]
impl StructuredExtractionConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_schema(&self) -> String {
        self.schema.clone()
    }

    #[php(getter)]
    pub fn get_llm(&self) -> LlmConfig {
        self.llm.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrQualityThresholds")]
pub struct OcrQualityThresholds {
    /// Minimum total non-whitespace characters to consider text substantive.
    #[php(prop, name = "min_total_non_whitespace")]
    pub min_total_non_whitespace: i64,
    /// Minimum non-whitespace characters per page on average.
    #[php(prop, name = "min_non_whitespace_per_page")]
    pub min_non_whitespace_per_page: f64,
    /// Minimum character count for a word to be "meaningful".
    #[php(prop, name = "min_meaningful_word_len")]
    pub min_meaningful_word_len: i64,
    /// Minimum count of meaningful words before text is accepted.
    #[php(prop, name = "min_meaningful_words")]
    pub min_meaningful_words: i64,
    /// Minimum alphanumeric ratio (non-whitespace chars that are alphanumeric).
    #[php(prop, name = "min_alnum_ratio")]
    pub min_alnum_ratio: f64,
    /// Minimum Unicode replacement characters (U+FFFD) to trigger OCR fallback.
    #[php(prop, name = "min_garbage_chars")]
    pub min_garbage_chars: i64,
    /// Maximum fraction of short (1-2 char) words before text is considered fragmented.
    #[php(prop, name = "max_fragmented_word_ratio")]
    pub max_fragmented_word_ratio: f64,
    /// Critical fragmentation threshold — triggers OCR regardless of meaningful words.
    /// Normal English text has ~20-30% short words. 80%+ is definitive garbage.
    #[php(prop, name = "critical_fragmented_word_ratio")]
    pub critical_fragmented_word_ratio: f64,
    /// Minimum average word length. Below this with enough words indicates garbled extraction.
    #[php(prop, name = "min_avg_word_length")]
    pub min_avg_word_length: f64,
    /// Minimum word count before average word length check applies.
    #[php(prop, name = "min_words_for_avg_length_check")]
    pub min_words_for_avg_length_check: i64,
    /// Minimum consecutive word repetition ratio to detect column scrambling.
    #[php(prop, name = "min_consecutive_repeat_ratio")]
    pub min_consecutive_repeat_ratio: f64,
    /// Minimum word count before consecutive repetition check is applied.
    #[php(prop, name = "min_words_for_repeat_check")]
    pub min_words_for_repeat_check: i64,
    /// Minimum character count for "substantive markdown" OCR skip gate.
    #[php(prop, name = "substantive_min_chars")]
    pub substantive_min_chars: i64,
    /// Minimum character count for "non-text content" OCR skip gate.
    #[php(prop, name = "non_text_min_chars")]
    pub non_text_min_chars: i64,
    /// Alphanumeric+whitespace ratio threshold for skip decisions.
    #[php(prop, name = "alnum_ws_ratio_threshold")]
    pub alnum_ws_ratio_threshold: f64,
    /// Minimum quality score (0.0-1.0) for a pipeline stage result to be accepted.
    /// If the result from a backend scores below this, try the next backend.
    #[php(prop, name = "pipeline_min_quality")]
    pub pipeline_min_quality: f64,
}

#[php_impl]
impl OcrQualityThresholds {
    pub fn __construct(
        min_total_non_whitespace: Option<i64>,
        min_non_whitespace_per_page: Option<f64>,
        min_meaningful_word_len: Option<i64>,
        min_meaningful_words: Option<i64>,
        min_alnum_ratio: Option<f64>,
        min_garbage_chars: Option<i64>,
        max_fragmented_word_ratio: Option<f64>,
        critical_fragmented_word_ratio: Option<f64>,
        min_avg_word_length: Option<f64>,
        min_words_for_avg_length_check: Option<i64>,
        min_consecutive_repeat_ratio: Option<f64>,
        min_words_for_repeat_check: Option<i64>,
        substantive_min_chars: Option<i64>,
        non_text_min_chars: Option<i64>,
        alnum_ws_ratio_threshold: Option<f64>,
        pipeline_min_quality: Option<f64>,
    ) -> Self {
        Self {
            min_total_non_whitespace: min_total_non_whitespace.unwrap_or(64),
            min_non_whitespace_per_page: min_non_whitespace_per_page.unwrap_or(32.0),
            min_meaningful_word_len: min_meaningful_word_len.unwrap_or(4),
            min_meaningful_words: min_meaningful_words.unwrap_or(3),
            min_alnum_ratio: min_alnum_ratio.unwrap_or(0.3),
            min_garbage_chars: min_garbage_chars.unwrap_or(5),
            max_fragmented_word_ratio: max_fragmented_word_ratio.unwrap_or(0.6),
            critical_fragmented_word_ratio: critical_fragmented_word_ratio.unwrap_or(0.8),
            min_avg_word_length: min_avg_word_length.unwrap_or(2.0),
            min_words_for_avg_length_check: min_words_for_avg_length_check.unwrap_or(50),
            min_consecutive_repeat_ratio: min_consecutive_repeat_ratio.unwrap_or(0.08),
            min_words_for_repeat_check: min_words_for_repeat_check.unwrap_or(50),
            substantive_min_chars: substantive_min_chars.unwrap_or(100),
            non_text_min_chars: non_text_min_chars.unwrap_or(20),
            alnum_ws_ratio_threshold: alnum_ws_ratio_threshold.unwrap_or(0.4),
            pipeline_min_quality: pipeline_min_quality.unwrap_or(0.5),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> OcrQualityThresholds {
        kreuzberg::OcrQualityThresholds::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrPipelineStage")]
pub struct OcrPipelineStage {
    /// Backend name: "tesseract", "paddleocr", "easyocr", or a custom registered name.
    #[php(prop, name = "backend")]
    pub backend: String,
    /// Priority weight (higher = tried first). Stages are sorted by priority descending.
    #[php(prop, name = "priority")]
    pub priority: u32,
    /// Language override for this stage (None = use parent OcrConfig.language).
    #[php(prop, name = "language")]
    pub language: Option<String>,
    /// Tesseract-specific config override for this stage.
    pub tesseract_config: Option<TesseractConfig>,
    /// PaddleOCR-specific config for this stage.
    pub paddle_ocr_config: Option<String>,
    /// VLM config override for this pipeline stage.
    pub vlm_config: Option<LlmConfig>,
}

#[php_impl]
impl OcrPipelineStage {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_tesseract_config(&self) -> Option<TesseractConfig> {
        self.tesseract_config.clone()
    }

    #[php(getter)]
    pub fn get_paddle_ocr_config(&self) -> Option<String> {
        self.paddle_ocr_config.clone()
    }

    #[php(getter)]
    pub fn get_vlm_config(&self) -> Option<LlmConfig> {
        self.vlm_config.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrPipelineConfig")]
pub struct OcrPipelineConfig {
    /// Ordered list of backends to try. Sorted by priority (descending) at runtime.
    pub stages: Vec<OcrPipelineStage>,
    /// Quality thresholds for deciding whether to accept a result or try the next backend.
    pub quality_thresholds: OcrQualityThresholds,
}

#[php_impl]
impl OcrPipelineConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_stages(&self) -> Vec<OcrPipelineStage> {
        self.stages.clone()
    }

    #[php(getter)]
    pub fn get_quality_thresholds(&self) -> OcrQualityThresholds {
        self.quality_thresholds.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrConfig")]
pub struct OcrConfig {
    /// Whether OCR is enabled.
    ///
    /// Setting `enabled: false` is a shorthand for `disable_ocr: true` on the parent
    /// [`ExtractionConfig`](crate::core::config::ExtractionConfig). Images return
    /// metadata only; PDFs use native text extraction without OCR fallback.
    ///
    /// Defaults to `true`. When `false`, all other OCR settings are ignored.
    #[php(prop, name = "enabled")]
    pub enabled: bool,
    /// OCR backend: tesseract, easyocr, paddleocr
    #[php(prop, name = "backend")]
    pub backend: String,
    /// Language code (e.g., "eng", "deu")
    #[php(prop, name = "language")]
    pub language: String,
    /// Tesseract-specific configuration (optional)
    pub tesseract_config: Option<TesseractConfig>,
    /// Output format for OCR results (optional, for format conversion)
    #[php(prop, name = "output_format")]
    pub output_format: Option<String>,
    /// PaddleOCR-specific configuration (optional, JSON passthrough)
    pub paddle_ocr_config: Option<String>,
    /// OCR element extraction configuration
    pub element_config: Option<OcrElementConfig>,
    /// Quality thresholds for the native-text-to-OCR fallback decision.
    /// When None, uses compiled defaults (matching previous hardcoded behavior).
    pub quality_thresholds: Option<OcrQualityThresholds>,
    /// Multi-backend OCR pipeline configuration. When set, enables weighted
    /// fallback across multiple OCR backends based on output quality.
    /// When None, uses the single `backend` field (same as today).
    pub pipeline: Option<OcrPipelineConfig>,
    /// Enable automatic page rotation based on orientation detection.
    ///
    /// When enabled, uses Tesseract's `DetectOrientationScript()` to detect
    /// page orientation (0/90/180/270 degrees) before OCR. If the page is
    /// rotated with high confidence, the image is corrected before recognition.
    /// This is critical for handling rotated scanned documents.
    #[php(prop, name = "auto_rotate")]
    pub auto_rotate: bool,
    /// VLM (Vision Language Model) OCR configuration.
    ///
    /// Required when `backend` is `"vlm"`. Uses liter-llm to send page
    /// images to a vision model for text extraction.
    pub vlm_config: Option<LlmConfig>,
    /// Custom Jinja2 prompt template for VLM OCR.
    ///
    /// When `None`, uses the default template. Available variables:
    /// - `{{ language }}` — The document language code (e.g., "eng", "deu").
    #[php(prop, name = "vlm_prompt")]
    pub vlm_prompt: Option<String>,
}

#[php_impl]
impl OcrConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_tesseract_config(&self) -> Option<TesseractConfig> {
        self.tesseract_config.clone()
    }

    #[php(getter)]
    pub fn get_paddle_ocr_config(&self) -> Option<String> {
        self.paddle_ocr_config.clone()
    }

    #[php(getter)]
    pub fn get_element_config(&self) -> Option<OcrElementConfig> {
        self.element_config.clone()
    }

    #[php(getter)]
    pub fn get_quality_thresholds(&self) -> Option<OcrQualityThresholds> {
        self.quality_thresholds.clone()
    }

    #[php(getter)]
    pub fn get_pipeline(&self) -> Option<OcrPipelineConfig> {
        self.pipeline.clone()
    }

    #[php(getter)]
    pub fn get_vlm_config(&self) -> Option<LlmConfig> {
        self.vlm_config.clone()
    }

    pub fn validate(&self) -> PhpResult<()> {
        let core_self = kreuzberg::OcrConfig {
            enabled: self.enabled,
            backend: self.backend.clone(),
            language: self.language.clone(),
            tesseract_config: self.tesseract_config.clone().map(Into::into),
            output_format: Default::default(),
            paddle_ocr_config: Default::default(),
            element_config: self.element_config.clone().map(Into::into),
            quality_thresholds: self.quality_thresholds.clone().map(Into::into),
            pipeline: self.pipeline.clone().map(Into::into),
            auto_rotate: self.auto_rotate,
            vlm_config: self.vlm_config.clone().map(Into::into),
            vlm_prompt: self.vlm_prompt.clone(),
        };
        let result = core_self
            .validate()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn effective_thresholds(&self) -> OcrQualityThresholds {
        let core_self = kreuzberg::OcrConfig {
            enabled: self.enabled,
            backend: self.backend.clone(),
            language: self.language.clone(),
            tesseract_config: self.tesseract_config.clone().map(Into::into),
            output_format: Default::default(),
            paddle_ocr_config: Default::default(),
            element_config: self.element_config.clone().map(Into::into),
            quality_thresholds: self.quality_thresholds.clone().map(Into::into),
            pipeline: self.pipeline.clone().map(Into::into),
            auto_rotate: self.auto_rotate,
            vlm_config: self.vlm_config.clone().map(Into::into),
            vlm_prompt: self.vlm_prompt.clone(),
        };
        core_self.effective_thresholds().into()
    }

    pub fn effective_pipeline(&self) -> Option<OcrPipelineConfig> {
        let core_self = kreuzberg::OcrConfig {
            enabled: self.enabled,
            backend: self.backend.clone(),
            language: self.language.clone(),
            tesseract_config: self.tesseract_config.clone().map(Into::into),
            output_format: Default::default(),
            paddle_ocr_config: Default::default(),
            element_config: self.element_config.clone().map(Into::into),
            quality_thresholds: self.quality_thresholds.clone().map(Into::into),
            pipeline: self.pipeline.clone().map(Into::into),
            auto_rotate: self.auto_rotate,
            vlm_config: self.vlm_config.clone().map(Into::into),
            vlm_prompt: self.vlm_prompt.clone(),
        };
        core_self.effective_pipeline().map(Into::into)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> OcrConfig {
        kreuzberg::OcrConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageConfig")]
pub struct PageConfig {
    /// Extract pages as separate array (ExtractionResult.pages)
    #[php(prop, name = "extract_pages")]
    pub extract_pages: bool,
    /// Insert page markers in main content string
    #[php(prop, name = "insert_page_markers")]
    pub insert_page_markers: bool,
    /// Page marker format (use {page_num} placeholder)
    /// Default: "\n\n<!-- PAGE {page_num} -->\n\n"
    #[php(prop, name = "marker_format")]
    pub marker_format: String,
}

#[php_impl]
impl PageConfig {
    pub fn __construct(
        extract_pages: Option<bool>,
        insert_page_markers: Option<bool>,
        marker_format: Option<String>,
    ) -> Self {
        Self {
            extract_pages: extract_pages.unwrap_or(false),
            insert_page_markers: insert_page_markers.unwrap_or(false),
            marker_format: marker_format.unwrap_or(
                "

    <!-- PAGE {page_num} -->

    "
                .to_string(),
            ),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> PageConfig {
        kreuzberg::PageConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PdfConfig")]
pub struct PdfConfig {
    /// PDF extraction backend. Default: `Pdfium`.
    #[php(prop, name = "backend")]
    pub backend: String,
    /// Extract images from PDF
    #[php(prop, name = "extract_images")]
    pub extract_images: bool,
    /// List of passwords to try when opening encrypted PDFs
    #[php(prop, name = "passwords")]
    pub passwords: Option<Vec<String>>,
    /// Extract PDF metadata
    #[php(prop, name = "extract_metadata")]
    pub extract_metadata: bool,
    /// Hierarchy extraction configuration (None = hierarchy extraction disabled)
    pub hierarchy: Option<HierarchyConfig>,
    /// Extract PDF annotations (text notes, highlights, links, stamps).
    /// Default: false
    #[php(prop, name = "extract_annotations")]
    pub extract_annotations: bool,
    /// Top margin fraction (0.0–1.0) of page height to exclude headers/running heads.
    /// Default: 0.06 (6%)
    #[php(prop, name = "top_margin_fraction")]
    pub top_margin_fraction: Option<f32>,
    /// Bottom margin fraction (0.0–1.0) of page height to exclude footers/page numbers.
    /// Default: 0.05 (5%)
    #[php(prop, name = "bottom_margin_fraction")]
    pub bottom_margin_fraction: Option<f32>,
    /// Allow single-column pseudo tables in extraction results.
    ///
    /// By default, tables with fewer than 2 columns (layout-guided) or 3 columns
    /// (heuristic) are rejected. When `true`, the minimum column count is relaxed
    /// to 1, allowing single-column structured data (glossaries, itemized lists)
    /// to be emitted as tables. Other quality filters (density, sparsity, prose
    /// detection) still apply.
    #[php(prop, name = "allow_single_column_tables")]
    pub allow_single_column_tables: bool,
}

#[php_impl]
impl PdfConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_hierarchy(&self) -> Option<HierarchyConfig> {
        self.hierarchy.clone()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> PdfConfig {
        kreuzberg::PdfConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HierarchyConfig")]
pub struct HierarchyConfig {
    /// Enable hierarchy extraction
    #[php(prop, name = "enabled")]
    pub enabled: bool,
    /// Number of font size clusters to use for hierarchy levels (1-7)
    ///
    /// Default: 6, which provides H1-H6 heading levels with body text.
    /// Larger values create more fine-grained hierarchy levels.
    #[php(prop, name = "k_clusters")]
    pub k_clusters: i64,
    /// Include bounding box information in hierarchy blocks
    #[php(prop, name = "include_bbox")]
    pub include_bbox: bool,
    /// OCR coverage threshold for smart OCR triggering (0.0-1.0)
    ///
    /// Determines when OCR should be triggered based on text block coverage.
    /// OCR is triggered when text blocks cover less than this fraction of the page.
    /// Default: 0.5 (trigger OCR if less than 50% of page has text)
    #[php(prop, name = "ocr_coverage_threshold")]
    pub ocr_coverage_threshold: Option<f32>,
}

#[php_impl]
impl HierarchyConfig {
    pub fn __construct(
        enabled: Option<bool>,
        k_clusters: Option<i64>,
        include_bbox: Option<bool>,
        ocr_coverage_threshold: Option<f32>,
    ) -> Self {
        Self {
            enabled: enabled.unwrap_or(true),
            k_clusters: k_clusters.unwrap_or(3),
            include_bbox: include_bbox.unwrap_or(true),
            ocr_coverage_threshold,
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> HierarchyConfig {
        kreuzberg::HierarchyConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PostProcessorConfig")]
pub struct PostProcessorConfig {
    /// Enable post-processors
    #[php(prop, name = "enabled")]
    pub enabled: bool,
    /// Whitelist of processor names to run (None = all enabled)
    #[php(prop, name = "enabled_processors")]
    pub enabled_processors: Option<Vec<String>>,
    /// Blacklist of processor names to skip (None = none disabled)
    #[php(prop, name = "disabled_processors")]
    pub disabled_processors: Option<Vec<String>>,
    /// Pre-computed AHashSet for O(1) enabled processor lookup
    #[php(prop, name = "enabled_set")]
    pub enabled_set: Option<String>,
    /// Pre-computed AHashSet for O(1) disabled processor lookup
    #[php(prop, name = "disabled_set")]
    pub disabled_set: Option<String>,
}

#[php_impl]
impl PostProcessorConfig {
    pub fn __construct(
        enabled: Option<bool>,
        enabled_processors: Option<Vec<String>>,
        disabled_processors: Option<Vec<String>>,
        enabled_set: Option<String>,
        disabled_set: Option<String>,
    ) -> Self {
        Self {
            enabled: enabled.unwrap_or(true),
            enabled_processors,
            disabled_processors,
            enabled_set,
            disabled_set,
        }
    }

    pub fn build_lookup_sets(&self) -> () {
        ()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> PostProcessorConfig {
        kreuzberg::PostProcessorConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ChunkingConfig")]
pub struct ChunkingConfig {
    /// Maximum size per chunk (in units determined by `sizing`).
    ///
    /// When `sizing` is `Characters` (default), this is the max character count.
    /// When using token-based sizing, this is the max token count.
    ///
    /// Default: 1000
    #[php(prop, name = "max_characters")]
    pub max_characters: i64,
    /// Overlap between chunks (in units determined by `sizing`).
    ///
    /// Default: 200
    #[php(prop, name = "overlap")]
    pub overlap: i64,
    /// Whether to trim whitespace from chunk boundaries.
    ///
    /// Default: true
    #[php(prop, name = "trim")]
    pub trim: bool,
    /// Type of chunker to use (Text or Markdown).
    ///
    /// Default: Text
    #[php(prop, name = "chunker_type")]
    pub chunker_type: String,
    /// Optional embedding configuration for chunk embeddings.
    pub embedding: Option<EmbeddingConfig>,
    /// Use a preset configuration (overrides individual settings if provided).
    #[php(prop, name = "preset")]
    pub preset: Option<String>,
    /// How to measure chunk size.
    ///
    /// Default: `Characters` (Unicode character count).
    /// Enable `chunking-tiktoken` or `chunking-tokenizers` features for token-based sizing.
    #[php(prop, name = "sizing")]
    pub sizing: String,
    /// When `true` and `chunker_type` is `Markdown`, prepend the heading hierarchy
    /// path (e.g. `"# Title > ## Section\n\n"`) to each chunk's content string.
    ///
    /// This is useful for RAG pipelines where each chunk needs self-contained
    /// context about its position in the document structure.
    ///
    /// Default: `false`
    #[php(prop, name = "prepend_heading_context")]
    pub prepend_heading_context: bool,
    /// Optional cosine similarity threshold for semantic topic boundary detection.
    ///
    /// Only used when `chunker_type` is `Semantic` and an `EmbeddingConfig` is
    /// provided. You almost never need to set this. When omitted, defaults to
    /// `0.75` which works well for most documents. Lower values detect more
    /// topic boundaries (more, smaller chunks); higher values detect fewer.
    /// Range: `0.0..=1.0`.
    #[php(prop, name = "topic_threshold")]
    pub topic_threshold: Option<f32>,
}

#[php_impl]
impl ChunkingConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_embedding(&self) -> Option<EmbeddingConfig> {
        self.embedding.clone()
    }

    pub fn with_chunker_type(&self, chunker_type: String) -> ChunkingConfig {
        panic!("alef: with_chunker_type not auto-delegatable")
    }

    pub fn with_sizing(&self, sizing: String) -> ChunkingConfig {
        panic!("alef: with_sizing not auto-delegatable")
    }

    pub fn with_prepend_heading_context(&self, prepend: bool) -> ChunkingConfig {
        let core_self = kreuzberg::ChunkingConfig {
            max_characters: self.max_characters as usize,
            overlap: self.overlap as usize,
            trim: self.trim,
            chunker_type: match self.chunker_type.as_str() {
                "Text" => kreuzberg::ChunkerType::Text,
                "Markdown" => kreuzberg::ChunkerType::Markdown,
                "Yaml" => kreuzberg::ChunkerType::Yaml,
                "Semantic" => kreuzberg::ChunkerType::Semantic,
                _ => kreuzberg::ChunkerType::Text,
            },
            embedding: self.embedding.clone().map(Into::into),
            preset: self.preset.clone(),
            sizing: match self.sizing.as_str() {
                "Characters" => kreuzberg::ChunkSizing::Characters,
                "Tokenizer" => kreuzberg::ChunkSizing::Tokenizer {
                    model: Default::default(),
                    cache_dir: Default::default(),
                },
                _ => kreuzberg::ChunkSizing::Characters,
            },
            prepend_heading_context: self.prepend_heading_context,
            topic_threshold: self.topic_threshold,
        };
        core_self.with_prepend_heading_context(prepend).into()
    }

    pub fn with_topic_threshold(&self, threshold: f32) -> ChunkingConfig {
        let core_self = kreuzberg::ChunkingConfig {
            max_characters: self.max_characters as usize,
            overlap: self.overlap as usize,
            trim: self.trim,
            chunker_type: match self.chunker_type.as_str() {
                "Text" => kreuzberg::ChunkerType::Text,
                "Markdown" => kreuzberg::ChunkerType::Markdown,
                "Yaml" => kreuzberg::ChunkerType::Yaml,
                "Semantic" => kreuzberg::ChunkerType::Semantic,
                _ => kreuzberg::ChunkerType::Text,
            },
            embedding: self.embedding.clone().map(Into::into),
            preset: self.preset.clone(),
            sizing: match self.sizing.as_str() {
                "Characters" => kreuzberg::ChunkSizing::Characters,
                "Tokenizer" => kreuzberg::ChunkSizing::Tokenizer {
                    model: Default::default(),
                    cache_dir: Default::default(),
                },
                _ => kreuzberg::ChunkSizing::Characters,
            },
            prepend_heading_context: self.prepend_heading_context,
            topic_threshold: self.topic_threshold,
        };
        core_self.with_topic_threshold(threshold).into()
    }

    pub fn resolve_preset(&self) -> ChunkingConfig {
        let core_self = kreuzberg::ChunkingConfig {
            max_characters: self.max_characters as usize,
            overlap: self.overlap as usize,
            trim: self.trim,
            chunker_type: match self.chunker_type.as_str() {
                "Text" => kreuzberg::ChunkerType::Text,
                "Markdown" => kreuzberg::ChunkerType::Markdown,
                "Yaml" => kreuzberg::ChunkerType::Yaml,
                "Semantic" => kreuzberg::ChunkerType::Semantic,
                _ => kreuzberg::ChunkerType::Text,
            },
            embedding: self.embedding.clone().map(Into::into),
            preset: self.preset.clone(),
            sizing: match self.sizing.as_str() {
                "Characters" => kreuzberg::ChunkSizing::Characters,
                "Tokenizer" => kreuzberg::ChunkSizing::Tokenizer {
                    model: Default::default(),
                    cache_dir: Default::default(),
                },
                _ => kreuzberg::ChunkSizing::Characters,
            },
            prepend_heading_context: self.prepend_heading_context,
            topic_threshold: self.topic_threshold,
        };
        core_self.resolve_preset().into()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> ChunkingConfig {
        kreuzberg::ChunkingConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmbeddingConfig")]
pub struct EmbeddingConfig {
    /// The embedding model to use (defaults to "balanced" preset if not specified)
    #[php(prop, name = "model")]
    pub model: String,
    /// Whether to normalize embedding vectors (recommended for cosine similarity)
    #[php(prop, name = "normalize")]
    pub normalize: bool,
    /// Batch size for embedding generation
    #[php(prop, name = "batch_size")]
    pub batch_size: i64,
    /// Show model download progress
    #[php(prop, name = "show_download_progress")]
    pub show_download_progress: bool,
    /// Custom cache directory for model files
    ///
    /// Defaults to `~/.cache/kreuzberg/embeddings/` if not specified.
    /// Allows full customization of model download location.
    #[php(prop, name = "cache_dir")]
    pub cache_dir: Option<String>,
    /// Hardware acceleration for the embedding ONNX model.
    ///
    /// When set, controls which execution provider (CPU, CUDA, CoreML, TensorRT)
    /// is used for inference. Defaults to `None` (auto-select per platform).
    pub acceleration: Option<AccelerationConfig>,
}

#[php_impl]
impl EmbeddingConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_acceleration(&self) -> Option<AccelerationConfig> {
        self.acceleration.clone()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> EmbeddingConfig {
        kreuzberg::EmbeddingConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TreeSitterConfig")]
pub struct TreeSitterConfig {
    /// Enable code intelligence processing (default: true).
    ///
    /// When `false`, tree-sitter analysis is completely skipped even if
    /// the config section is present.
    #[php(prop, name = "enabled")]
    pub enabled: bool,
    /// Custom cache directory for downloaded grammars.
    ///
    /// When `None`, uses the default: `~/.cache/tree-sitter-language-pack/v{version}/libs/`.
    #[php(prop, name = "cache_dir")]
    pub cache_dir: Option<String>,
    /// Languages to pre-download on init (e.g., `["python", "rust"]`).
    #[php(prop, name = "languages")]
    pub languages: Option<Vec<String>>,
    /// Language groups to pre-download (e.g., `["web", "systems", "scripting"]`).
    #[php(prop, name = "groups")]
    pub groups: Option<Vec<String>>,
    /// Processing options for code analysis.
    pub process: TreeSitterProcessConfig,
}

#[php_impl]
impl TreeSitterConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_process(&self) -> TreeSitterProcessConfig {
        self.process.clone()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> TreeSitterConfig {
        kreuzberg::TreeSitterConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TreeSitterProcessConfig")]
#[allow(clippy::similar_names)]
pub struct TreeSitterProcessConfig {
    /// Extract structural items (functions, classes, structs, etc.). Default: true.
    #[php(prop, name = "structure")]
    pub structure: bool,
    /// Extract import statements. Default: true.
    #[php(prop, name = "imports")]
    pub imports: bool,
    /// Extract export statements. Default: true.
    #[php(prop, name = "exports")]
    pub exports: bool,
    /// Extract comments. Default: false.
    #[php(prop, name = "comments")]
    pub comments: bool,
    /// Extract docstrings. Default: false.
    #[php(prop, name = "docstrings")]
    pub docstrings: bool,
    /// Extract symbol definitions. Default: false.
    #[php(prop, name = "symbols")]
    pub symbols: bool,
    /// Include parse diagnostics. Default: false.
    #[php(prop, name = "diagnostics")]
    pub diagnostics: bool,
    /// Maximum chunk size in bytes. `None` disables chunking.
    #[php(prop, name = "chunk_max_size")]
    pub chunk_max_size: Option<i64>,
    /// Content rendering mode for code extraction.
    #[php(prop, name = "content_mode")]
    pub content_mode: String,
}

#[php_impl]
impl TreeSitterProcessConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> TreeSitterProcessConfig {
        kreuzberg::TreeSitterProcessConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\SupportedFormat")]
pub struct SupportedFormat {
    /// File extension (without leading dot), e.g., "pdf", "docx"
    #[php(prop, name = "extension")]
    pub extension: String,
    /// MIME type string, e.g., "application/pdf"
    #[php(prop, name = "mime_type")]
    pub mime_type: String,
}

#[php_impl]
impl SupportedFormat {
    pub fn __construct(extension: String, mime_type: String) -> Self {
        Self { extension, mime_type }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ServerConfig")]
#[allow(clippy::similar_names)]
pub struct ServerConfig {
    /// Server host address (e.g., "127.0.0.1", "0.0.0.0")
    #[php(prop, name = "host")]
    pub host: String,
    /// Server port number
    #[php(prop, name = "port")]
    pub port: u16,
    /// CORS allowed origins. Empty vector means allow all origins.
    ///
    /// If this is an empty vector, the server will accept requests from any origin.
    /// If populated with specific origins (e.g., ["https://example.com"]), only
    /// those origins will be allowed.
    #[php(prop, name = "cors_origins")]
    pub cors_origins: Vec<String>,
    /// Maximum size of request body in bytes (default: 100 MB)
    #[php(prop, name = "max_request_body_bytes")]
    pub max_request_body_bytes: i64,
    /// Maximum size of multipart fields in bytes (default: 100 MB)
    #[php(prop, name = "max_multipart_field_bytes")]
    pub max_multipart_field_bytes: i64,
}

#[php_impl]
impl ServerConfig {
    pub fn __construct(
        host: Option<String>,
        port: Option<u16>,
        cors_origins: Option<Vec<String>>,
        max_request_body_bytes: Option<i64>,
        max_multipart_field_bytes: Option<i64>,
    ) -> Self {
        Self {
            host: host.unwrap_or_default(),
            port: port.unwrap_or_default(),
            cors_origins: cors_origins.unwrap_or_default(),
            max_request_body_bytes: max_request_body_bytes.unwrap_or_default(),
            max_multipart_field_bytes: max_multipart_field_bytes.unwrap_or_default(),
        }
    }

    pub fn listen_addr(&self) -> String {
        let core_self = kreuzberg::ServerConfig {
            host: self.host.clone(),
            port: self.port,
            cors_origins: self.cors_origins.clone(),
            max_request_body_bytes: self.max_request_body_bytes as usize,
            max_multipart_field_bytes: self.max_multipart_field_bytes as usize,
        };
        core_self.listen_addr()
    }

    pub fn cors_allows_all(&self) -> bool {
        let core_self = kreuzberg::ServerConfig {
            host: self.host.clone(),
            port: self.port,
            cors_origins: self.cors_origins.clone(),
            max_request_body_bytes: self.max_request_body_bytes as usize,
            max_multipart_field_bytes: self.max_multipart_field_bytes as usize,
        };
        core_self.cors_allows_all()
    }

    pub fn is_origin_allowed(&self, origin: String) -> bool {
        let core_self = kreuzberg::ServerConfig {
            host: self.host.clone(),
            port: self.port,
            cors_origins: self.cors_origins.clone(),
            max_request_body_bytes: self.max_request_body_bytes as usize,
            max_multipart_field_bytes: self.max_multipart_field_bytes as usize,
        };
        core_self.is_origin_allowed(&origin)
    }

    pub fn max_request_body_mb(&self) -> i64 {
        let core_self = kreuzberg::ServerConfig {
            host: self.host.clone(),
            port: self.port,
            cors_origins: self.cors_origins.clone(),
            max_request_body_bytes: self.max_request_body_bytes as usize,
            max_multipart_field_bytes: self.max_multipart_field_bytes as usize,
        };
        core_self.max_request_body_mb() as i64
    }

    pub fn max_multipart_field_mb(&self) -> i64 {
        let core_self = kreuzberg::ServerConfig {
            host: self.host.clone(),
            port: self.port,
            cors_origins: self.cors_origins.clone(),
            max_request_body_bytes: self.max_request_body_bytes as usize,
            max_multipart_field_bytes: self.max_multipart_field_bytes as usize,
        };
        core_self.max_multipart_field_mb() as i64
    }

    pub fn apply_env_overrides(&self) -> PhpResult<()> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: apply_env_overrides".to_string(),
        ))
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> ServerConfig {
        kreuzberg::ServerConfig::default().into()
    }

    pub fn from_file(path: String) -> PhpResult<ServerConfig> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: from_file".to_string(),
        ))
    }

    pub fn from_toml_file(path: String) -> PhpResult<ServerConfig> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: from_toml_file".to_string(),
        ))
    }

    pub fn from_yaml_file(path: String) -> PhpResult<ServerConfig> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: from_yaml_file".to_string(),
        ))
    }

    pub fn from_json_file(path: String) -> PhpResult<ServerConfig> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: from_json_file".to_string(),
        ))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\StructuredDataResult")]
pub struct StructuredDataResult {
    #[php(prop, name = "content")]
    pub content: String,
    #[php(prop, name = "format")]
    pub format: String,
    pub metadata: HashMap<String, String>,
    #[php(prop, name = "text_fields")]
    pub text_fields: Vec<String>,
}

#[php_impl]
impl StructuredDataResult {
    pub fn __construct(
        content: String,
        format: String,
        metadata: HashMap<String, String>,
        text_fields: Vec<String>,
    ) -> Self {
        Self {
            content,
            format,
            metadata,
            text_fields,
        }
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> HashMap<String, String> {
        self.metadata.clone()
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\StreamReader")]
pub struct StreamReader {
    inner: Arc<std::sync::Mutex<kreuzberg::extraction::hwp::reader::StreamReader>>,
}

#[php_impl]
impl StreamReader {
    pub fn read_u8(&self) -> PhpResult<u8> {
        let result = self
            .inner
            .read_u8()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn read_u16(&self) -> PhpResult<u16> {
        let result = self
            .inner
            .read_u16()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn read_u32(&self) -> PhpResult<u32> {
        let result = self
            .inner
            .read_u32()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn read_bytes(&self, len: i64) -> PhpResult<Vec<u8>> {
        let result = self
            .inner
            .read_bytes(len as usize)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn position(&self) -> i64 {
        self.inner.position() as i64
    }

    pub fn remaining(&self) -> i64 {
        self.inner.remaining() as i64
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ImageOcrResult")]
pub struct ImageOcrResult {
    /// Extracted text content
    #[php(prop, name = "content")]
    pub content: String,
    /// Character byte boundaries per frame (for multi-frame TIFFs)
    pub boundaries: Option<Vec<PageBoundary>>,
    /// Per-frame content information
    pub page_contents: Option<Vec<PageContent>>,
}

#[php_impl]
impl ImageOcrResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_boundaries(&self) -> Option<Vec<PageBoundary>> {
        self.boundaries.clone()
    }

    #[php(getter)]
    pub fn get_page_contents(&self) -> Option<Vec<PageContent>> {
        self.page_contents.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HtmlExtractionResult")]
pub struct HtmlExtractionResult {
    #[php(prop, name = "markdown")]
    pub markdown: String,
    pub images: Vec<ExtractedInlineImage>,
    #[php(prop, name = "warnings")]
    pub warnings: Vec<String>,
}

#[php_impl]
impl HtmlExtractionResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_images(&self) -> Vec<ExtractedInlineImage> {
        self.images.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractedInlineImage")]
pub struct ExtractedInlineImage {
    /// Uses `bytes::Bytes` for cheap cloning of large buffers.
    pub data: Vec<u8>,
    #[php(prop, name = "format")]
    pub format: String,
    #[php(prop, name = "filename")]
    pub filename: Option<String>,
    #[php(prop, name = "description")]
    pub description: Option<String>,
    #[php(prop, name = "dimensions")]
    pub dimensions: Option<String>,
    #[php(prop, name = "attributes")]
    pub attributes: Vec<String>,
}

#[php_impl]
impl ExtractedInlineImage {
    pub fn __construct(
        data: Vec<u8>,
        format: String,
        attributes: Vec<String>,
        filename: Option<String>,
        description: Option<String>,
        dimensions: Option<String>,
    ) -> Self {
        Self {
            data,
            format,
            filename,
            description,
            dimensions,
            attributes,
        }
    }

    #[php(getter)]
    pub fn get_data(&self) -> Vec<u8> {
        self.data.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Drawing")]
pub struct Drawing {
    #[php(prop, name = "drawing_type")]
    pub drawing_type: String,
    #[php(prop, name = "extent")]
    pub extent: Option<String>,
    #[php(prop, name = "doc_properties")]
    pub doc_properties: Option<String>,
    #[php(prop, name = "image_ref")]
    pub image_ref: Option<String>,
}

#[php_impl]
impl Drawing {
    pub fn __construct(
        drawing_type: Option<String>,
        extent: Option<String>,
        doc_properties: Option<String>,
        image_ref: Option<String>,
    ) -> Self {
        Self {
            drawing_type: drawing_type.unwrap_or_default(),
            extent,
            doc_properties,
            image_ref,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\AnchorProperties")]
#[allow(clippy::similar_names)]
pub struct AnchorProperties {
    #[php(prop, name = "behind_doc")]
    pub behind_doc: bool,
    #[php(prop, name = "layout_in_cell")]
    pub layout_in_cell: bool,
    #[php(prop, name = "relative_height")]
    pub relative_height: Option<i64>,
    #[php(prop, name = "position_h")]
    pub position_h: Option<String>,
    #[php(prop, name = "position_v")]
    pub position_v: Option<String>,
    #[php(prop, name = "wrap_type")]
    pub wrap_type: String,
}

#[php_impl]
impl AnchorProperties {
    pub fn __construct(
        behind_doc: Option<bool>,
        layout_in_cell: Option<bool>,
        relative_height: Option<i64>,
        position_h: Option<String>,
        position_v: Option<String>,
        wrap_type: Option<String>,
    ) -> Self {
        Self {
            behind_doc: behind_doc.unwrap_or_default(),
            layout_in_cell: layout_in_cell.unwrap_or_default(),
            relative_height,
            position_h,
            position_v,
            wrap_type: wrap_type.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HeaderFooter")]
pub struct HeaderFooter {
    #[php(prop, name = "paragraphs")]
    pub paragraphs: Vec<String>,
    #[php(prop, name = "tables")]
    pub tables: Vec<String>,
    #[php(prop, name = "header_type")]
    pub header_type: String,
}

#[php_impl]
impl HeaderFooter {
    pub fn __construct(
        paragraphs: Option<Vec<String>>,
        tables: Option<Vec<String>>,
        header_type: Option<String>,
    ) -> Self {
        Self {
            paragraphs: paragraphs.unwrap_or_default(),
            tables: tables.unwrap_or_default(),
            header_type: header_type.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Note")]
pub struct Note {
    #[php(prop, name = "id")]
    pub id: String,
    #[php(prop, name = "note_type")]
    pub note_type: String,
    #[php(prop, name = "paragraphs")]
    pub paragraphs: Vec<String>,
}

#[php_impl]
impl Note {
    pub fn __construct(id: String, note_type: String, paragraphs: Vec<String>) -> Self {
        Self {
            id,
            note_type,
            paragraphs,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageMarginsPoints")]
pub struct PageMarginsPoints {
    #[php(prop, name = "top")]
    pub top: Option<f64>,
    #[php(prop, name = "right")]
    pub right: Option<f64>,
    #[php(prop, name = "bottom")]
    pub bottom: Option<f64>,
    #[php(prop, name = "left")]
    pub left: Option<f64>,
    #[php(prop, name = "header")]
    pub header: Option<f64>,
    #[php(prop, name = "footer")]
    pub footer: Option<f64>,
    #[php(prop, name = "gutter")]
    pub gutter: Option<f64>,
}

#[php_impl]
impl PageMarginsPoints {
    pub fn __construct(
        top: Option<f64>,
        right: Option<f64>,
        bottom: Option<f64>,
        left: Option<f64>,
        header: Option<f64>,
        footer: Option<f64>,
        gutter: Option<f64>,
    ) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
            header,
            footer,
            gutter,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\StyleDefinition")]
pub struct StyleDefinition {
    /// The style ID (`w:styleId` attribute).
    #[php(prop, name = "id")]
    pub id: String,
    /// Human-readable name (`<w:name w:val="..."/>`).
    #[php(prop, name = "name")]
    pub name: Option<String>,
    /// Style type: paragraph, character, table, or numbering.
    #[php(prop, name = "style_type")]
    pub style_type: String,
    /// ID of the parent style (`<w:basedOn w:val="..."/>`).
    #[php(prop, name = "based_on")]
    pub based_on: Option<String>,
    /// ID of the style to apply to the next paragraph (`<w:next w:val="..."/>`).
    #[php(prop, name = "next_style")]
    pub next_style: Option<String>,
    /// Whether this is the default style for its type.
    #[php(prop, name = "is_default")]
    pub is_default: bool,
    /// Paragraph properties defined directly on this style.
    #[php(prop, name = "paragraph_properties")]
    pub paragraph_properties: String,
    /// Run properties defined directly on this style.
    #[php(prop, name = "run_properties")]
    pub run_properties: String,
}

#[php_impl]
impl StyleDefinition {
    pub fn __construct(
        id: String,
        style_type: String,
        is_default: bool,
        paragraph_properties: String,
        run_properties: String,
        name: Option<String>,
        based_on: Option<String>,
        next_style: Option<String>,
    ) -> Self {
        Self {
            id,
            name,
            style_type,
            based_on,
            next_style,
            is_default,
            paragraph_properties,
            run_properties,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ResolvedStyle")]
pub struct ResolvedStyle {
    #[php(prop, name = "paragraph_properties")]
    pub paragraph_properties: String,
    #[php(prop, name = "run_properties")]
    pub run_properties: String,
}

#[php_impl]
impl ResolvedStyle {
    pub fn __construct(paragraph_properties: Option<String>, run_properties: Option<String>) -> Self {
        Self {
            paragraph_properties: paragraph_properties.unwrap_or_default(),
            run_properties: run_properties.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TableProperties")]
pub struct TableProperties {
    #[php(prop, name = "style_id")]
    pub style_id: Option<String>,
    #[php(prop, name = "width")]
    pub width: Option<String>,
    #[php(prop, name = "alignment")]
    pub alignment: Option<String>,
    #[php(prop, name = "layout")]
    pub layout: Option<String>,
    #[php(prop, name = "look")]
    pub look: Option<String>,
    #[php(prop, name = "borders")]
    pub borders: Option<String>,
    #[php(prop, name = "cell_margins")]
    pub cell_margins: Option<String>,
    #[php(prop, name = "indent")]
    pub indent: Option<String>,
    #[php(prop, name = "caption")]
    pub caption: Option<String>,
}

#[php_impl]
impl TableProperties {
    pub fn __construct(
        style_id: Option<String>,
        width: Option<String>,
        alignment: Option<String>,
        layout: Option<String>,
        look: Option<String>,
        borders: Option<String>,
        cell_margins: Option<String>,
        indent: Option<String>,
        caption: Option<String>,
    ) -> Self {
        Self {
            style_id,
            width,
            alignment,
            layout,
            look,
            borders,
            cell_margins,
            indent,
            caption,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\XlsxAppProperties")]
pub struct XlsxAppProperties {
    /// Application name (e.g., "Microsoft Excel")
    #[php(prop, name = "application")]
    pub application: Option<String>,
    /// Application version
    #[php(prop, name = "app_version")]
    pub app_version: Option<String>,
    /// Document security level
    #[php(prop, name = "doc_security")]
    pub doc_security: Option<i32>,
    /// Scale crop flag
    #[php(prop, name = "scale_crop")]
    pub scale_crop: Option<bool>,
    /// Links up to date flag
    #[php(prop, name = "links_up_to_date")]
    pub links_up_to_date: Option<bool>,
    /// Shared document flag
    #[php(prop, name = "shared_doc")]
    pub shared_doc: Option<bool>,
    /// Hyperlinks changed flag
    #[php(prop, name = "hyperlinks_changed")]
    pub hyperlinks_changed: Option<bool>,
    /// Company name
    #[php(prop, name = "company")]
    pub company: Option<String>,
    /// Worksheet names
    #[php(prop, name = "worksheet_names")]
    pub worksheet_names: Vec<String>,
}

#[php_impl]
impl XlsxAppProperties {
    pub fn __construct(
        application: Option<String>,
        app_version: Option<String>,
        doc_security: Option<i32>,
        scale_crop: Option<bool>,
        links_up_to_date: Option<bool>,
        shared_doc: Option<bool>,
        hyperlinks_changed: Option<bool>,
        company: Option<String>,
        worksheet_names: Option<Vec<String>>,
    ) -> Self {
        Self {
            application,
            app_version,
            doc_security,
            scale_crop,
            links_up_to_date,
            shared_doc,
            hyperlinks_changed,
            company,
            worksheet_names: worksheet_names.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PptxAppProperties")]
pub struct PptxAppProperties {
    /// Application name (e.g., "Microsoft Office PowerPoint")
    #[php(prop, name = "application")]
    pub application: Option<String>,
    /// Application version
    #[php(prop, name = "app_version")]
    pub app_version: Option<String>,
    /// Total editing time in minutes
    #[php(prop, name = "total_time")]
    pub total_time: Option<i32>,
    /// Company name
    #[php(prop, name = "company")]
    pub company: Option<String>,
    /// Document security level
    #[php(prop, name = "doc_security")]
    pub doc_security: Option<i32>,
    /// Scale crop flag
    #[php(prop, name = "scale_crop")]
    pub scale_crop: Option<bool>,
    /// Links up to date flag
    #[php(prop, name = "links_up_to_date")]
    pub links_up_to_date: Option<bool>,
    /// Shared document flag
    #[php(prop, name = "shared_doc")]
    pub shared_doc: Option<bool>,
    /// Hyperlinks changed flag
    #[php(prop, name = "hyperlinks_changed")]
    pub hyperlinks_changed: Option<bool>,
    /// Number of slides
    #[php(prop, name = "slides")]
    pub slides: Option<i32>,
    /// Number of notes
    #[php(prop, name = "notes")]
    pub notes: Option<i32>,
    /// Number of hidden slides
    #[php(prop, name = "hidden_slides")]
    pub hidden_slides: Option<i32>,
    /// Number of multimedia clips
    #[php(prop, name = "multimedia_clips")]
    pub multimedia_clips: Option<i32>,
    /// Presentation format (e.g., "Widescreen", "Standard")
    #[php(prop, name = "presentation_format")]
    pub presentation_format: Option<String>,
    /// Slide titles
    #[php(prop, name = "slide_titles")]
    pub slide_titles: Vec<String>,
}

#[php_impl]
impl PptxAppProperties {
    pub fn __construct(
        application: Option<String>,
        app_version: Option<String>,
        total_time: Option<i32>,
        company: Option<String>,
        doc_security: Option<i32>,
        scale_crop: Option<bool>,
        links_up_to_date: Option<bool>,
        shared_doc: Option<bool>,
        hyperlinks_changed: Option<bool>,
        slides: Option<i32>,
        notes: Option<i32>,
        hidden_slides: Option<i32>,
        multimedia_clips: Option<i32>,
        presentation_format: Option<String>,
        slide_titles: Option<Vec<String>>,
    ) -> Self {
        Self {
            application,
            app_version,
            total_time,
            company,
            doc_security,
            scale_crop,
            links_up_to_date,
            shared_doc,
            hyperlinks_changed,
            slides,
            notes,
            hidden_slides,
            multimedia_clips,
            presentation_format,
            slide_titles: slide_titles.unwrap_or_default(),
        }
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\CustomProperties")]
pub struct CustomProperties {
    inner: Arc<kreuzberg::extraction::CustomProperties>,
}

#[php_impl]
impl CustomProperties {}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OdtProperties")]
pub struct OdtProperties {
    /// Document title (dc:title)
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Document subject/topic (dc:subject)
    #[php(prop, name = "subject")]
    pub subject: Option<String>,
    /// Current document creator/author (dc:creator)
    #[php(prop, name = "creator")]
    pub creator: Option<String>,
    /// Initial creator of the document (meta:initial-creator)
    #[php(prop, name = "initial_creator")]
    pub initial_creator: Option<String>,
    /// Keywords or tags (meta:keyword)
    #[php(prop, name = "keywords")]
    pub keywords: Option<String>,
    /// Document description (dc:description)
    #[php(prop, name = "description")]
    pub description: Option<String>,
    /// Current modification date (dc:date)
    #[php(prop, name = "date")]
    pub date: Option<String>,
    /// Initial creation date (meta:creation-date)
    #[php(prop, name = "creation_date")]
    pub creation_date: Option<String>,
    /// Document language (dc:language)
    #[php(prop, name = "language")]
    pub language: Option<String>,
    /// Generator/application that created the document (meta:generator)
    #[php(prop, name = "generator")]
    pub generator: Option<String>,
    /// Editing duration in ISO 8601 format (meta:editing-duration)
    #[php(prop, name = "editing_duration")]
    pub editing_duration: Option<String>,
    /// Number of edits/revisions (meta:editing-cycles)
    #[php(prop, name = "editing_cycles")]
    pub editing_cycles: Option<String>,
    /// Document statistics - page count (meta:page-count)
    #[php(prop, name = "page_count")]
    pub page_count: Option<i32>,
    /// Document statistics - word count (meta:word-count)
    #[php(prop, name = "word_count")]
    pub word_count: Option<i32>,
    /// Document statistics - character count (meta:character-count)
    #[php(prop, name = "character_count")]
    pub character_count: Option<i32>,
    /// Document statistics - paragraph count (meta:paragraph-count)
    #[php(prop, name = "paragraph_count")]
    pub paragraph_count: Option<i32>,
    /// Document statistics - table count (meta:table-count)
    #[php(prop, name = "table_count")]
    pub table_count: Option<i32>,
    /// Document statistics - image count (meta:image-count)
    #[php(prop, name = "image_count")]
    pub image_count: Option<i32>,
}

#[php_impl]
impl OdtProperties {
    pub fn __construct(
        title: Option<String>,
        subject: Option<String>,
        creator: Option<String>,
        initial_creator: Option<String>,
        keywords: Option<String>,
        description: Option<String>,
        date: Option<String>,
        creation_date: Option<String>,
        language: Option<String>,
        generator: Option<String>,
        editing_duration: Option<String>,
        editing_cycles: Option<String>,
        page_count: Option<i32>,
        word_count: Option<i32>,
        character_count: Option<i32>,
        paragraph_count: Option<i32>,
        table_count: Option<i32>,
        image_count: Option<i32>,
    ) -> Self {
        Self {
            title,
            subject,
            creator,
            initial_creator,
            keywords,
            description,
            date,
            creation_date,
            language,
            generator,
            editing_duration,
            editing_cycles,
            page_count,
            word_count,
            character_count,
            paragraph_count,
            table_count,
            image_count,
        }
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\ZipBombValidator")]
pub struct ZipBombValidator {
    inner: Arc<kreuzberg::extractors::security::ZipBombValidator>,
}

#[php_impl]
impl ZipBombValidator {}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\StringGrowthValidator")]
pub struct StringGrowthValidator {
    inner: Arc<std::sync::Mutex<kreuzberg::extractors::security::StringGrowthValidator>>,
}

#[php_impl]
impl StringGrowthValidator {
    pub fn check_append(&self, len: i64) -> PhpResult<()> {
        self.inner
            .check_append(len as usize)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(())
    }

    pub fn current_size(&self) -> i64 {
        self.inner.current_size() as i64
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\IterationValidator")]
pub struct IterationValidator {
    inner: Arc<std::sync::Mutex<kreuzberg::extractors::security::IterationValidator>>,
}

#[php_impl]
impl IterationValidator {
    pub fn check_iteration(&self) -> PhpResult<()> {
        self.inner
            .check_iteration()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(())
    }

    pub fn current_count(&self) -> i64 {
        self.inner.current_count() as i64
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\DepthValidator")]
pub struct DepthValidator {
    inner: Arc<std::sync::Mutex<kreuzberg::extractors::security::DepthValidator>>,
}

#[php_impl]
impl DepthValidator {
    pub fn push(&self) -> PhpResult<()> {
        self.inner
            .push()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(())
    }

    pub fn pop(&self) -> () {
        self.inner.pop()
    }

    pub fn current_depth(&self) -> i64 {
        self.inner.current_depth() as i64
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\EntityValidator")]
pub struct EntityValidator {
    inner: Arc<kreuzberg::extractors::security::EntityValidator>,
}

#[php_impl]
impl EntityValidator {
    pub fn validate(&self, content: String) -> PhpResult<()> {
        self.inner
            .validate(&content)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(())
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\TableValidator")]
pub struct TableValidator {
    inner: Arc<std::sync::Mutex<kreuzberg::extractors::security::TableValidator>>,
}

#[php_impl]
impl TableValidator {
    pub fn add_cells(&self, count: i64) -> PhpResult<()> {
        self.inner
            .add_cells(count as usize)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(())
    }

    pub fn current_cells(&self) -> i64 {
        self.inner.current_cells() as i64
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrFallbackDecision")]
pub struct OcrFallbackDecision {
    #[php(prop, name = "stats")]
    pub stats: String,
    #[php(prop, name = "avg_non_whitespace")]
    pub avg_non_whitespace: f64,
    #[php(prop, name = "avg_alnum")]
    pub avg_alnum: f64,
    #[php(prop, name = "fallback")]
    pub fallback: bool,
}

#[php_impl]
impl OcrFallbackDecision {
    pub fn __construct(stats: String, avg_non_whitespace: f64, avg_alnum: f64, fallback: bool) -> Self {
        Self {
            stats,
            avg_non_whitespace,
            avg_alnum,
            fallback,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TokenReductionConfig")]
pub struct TokenReductionConfig {
    #[php(prop, name = "level")]
    pub level: String,
    #[php(prop, name = "language_hint")]
    pub language_hint: Option<String>,
    #[php(prop, name = "preserve_markdown")]
    pub preserve_markdown: bool,
    #[php(prop, name = "preserve_code")]
    pub preserve_code: bool,
    #[php(prop, name = "semantic_threshold")]
    pub semantic_threshold: f32,
    #[php(prop, name = "enable_parallel")]
    pub enable_parallel: bool,
    #[php(prop, name = "use_simd")]
    pub use_simd: bool,
    pub custom_stopwords: Option<HashMap<String, Vec<String>>>,
    #[php(prop, name = "preserve_patterns")]
    pub preserve_patterns: Vec<String>,
    #[php(prop, name = "target_reduction")]
    pub target_reduction: Option<f32>,
    #[php(prop, name = "enable_semantic_clustering")]
    pub enable_semantic_clustering: bool,
}

#[php_impl]
impl TokenReductionConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_custom_stopwords(&self) -> Option<HashMap<String, Vec<String>>> {
        self.custom_stopwords.clone()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> TokenReductionConfig {
        kreuzberg::TokenReductionConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PdfAnnotation")]
pub struct PdfAnnotation {
    /// The type of annotation.
    #[php(prop, name = "annotation_type")]
    pub annotation_type: String,
    /// Text content of the annotation (e.g., comment text, link URL).
    #[php(prop, name = "content")]
    pub content: Option<String>,
    /// Page number where the annotation appears (1-indexed).
    #[php(prop, name = "page_number")]
    pub page_number: i64,
    /// Bounding box of the annotation on the page.
    #[php(prop, name = "bounding_box")]
    pub bounding_box: Option<String>,
}

#[php_impl]
impl PdfAnnotation {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DjotContent")]
pub struct DjotContent {
    /// Plain text representation for backwards compatibility
    #[php(prop, name = "plain_text")]
    pub plain_text: String,
    /// Structured block-level content
    pub blocks: Vec<FormattedBlock>,
    /// Metadata from YAML frontmatter
    pub metadata: Metadata,
    /// Extracted tables as structured data
    #[php(prop, name = "tables")]
    pub tables: Vec<String>,
    /// Extracted images with metadata
    pub images: Vec<DjotImage>,
    /// Extracted links with URLs
    pub links: Vec<DjotLink>,
    /// Footnote definitions
    pub footnotes: Vec<Footnote>,
    /// Attributes mapped by element identifier (if present)
    #[php(prop, name = "attributes")]
    pub attributes: Vec<String>,
}

#[php_impl]
impl DjotContent {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_blocks(&self) -> Vec<FormattedBlock> {
        self.blocks.clone()
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> Metadata {
        self.metadata.clone()
    }

    #[php(getter)]
    pub fn get_images(&self) -> Vec<DjotImage> {
        self.images.clone()
    }

    #[php(getter)]
    pub fn get_links(&self) -> Vec<DjotLink> {
        self.links.clone()
    }

    #[php(getter)]
    pub fn get_footnotes(&self) -> Vec<Footnote> {
        self.footnotes.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\FormattedBlock")]
pub struct FormattedBlock {
    /// Type of block element
    #[php(prop, name = "block_type")]
    pub block_type: String,
    /// Heading level (1-6) for headings, or nesting level for lists
    #[php(prop, name = "level")]
    pub level: Option<i64>,
    /// Inline content within the block
    pub inline_content: Vec<InlineElement>,
    /// Element attributes (classes, IDs, key-value pairs)
    #[php(prop, name = "attributes")]
    pub attributes: Option<String>,
    /// Language identifier for code blocks
    #[php(prop, name = "language")]
    pub language: Option<String>,
    /// Raw code content for code blocks
    #[php(prop, name = "code")]
    pub code: Option<String>,
    /// Nested blocks for containers (blockquotes, list items, divs)
    pub children: Vec<FormattedBlock>,
}

#[php_impl]
impl FormattedBlock {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_inline_content(&self) -> Vec<InlineElement> {
        self.inline_content.clone()
    }

    #[php(getter)]
    pub fn get_children(&self) -> Vec<FormattedBlock> {
        self.children.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\InlineElement")]
pub struct InlineElement {
    /// Type of inline element
    #[php(prop, name = "element_type")]
    pub element_type: String,
    /// Text content
    #[php(prop, name = "content")]
    pub content: String,
    /// Element attributes
    #[php(prop, name = "attributes")]
    pub attributes: Option<String>,
    /// Additional metadata (e.g., href for links, src/alt for images)
    pub metadata: Option<HashMap<String, String>>,
}

#[php_impl]
impl InlineElement {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> Option<HashMap<String, String>> {
        self.metadata.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DjotImage")]
pub struct DjotImage {
    /// Image source URL or path
    #[php(prop, name = "src")]
    pub src: String,
    /// Alternative text
    #[php(prop, name = "alt")]
    pub alt: String,
    /// Optional title
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Element attributes
    #[php(prop, name = "attributes")]
    pub attributes: Option<String>,
}

#[php_impl]
impl DjotImage {
    pub fn __construct(src: String, alt: String, title: Option<String>, attributes: Option<String>) -> Self {
        Self {
            src,
            alt,
            title,
            attributes,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DjotLink")]
pub struct DjotLink {
    /// Link URL
    #[php(prop, name = "url")]
    pub url: String,
    /// Link text content
    #[php(prop, name = "text")]
    pub text: String,
    /// Optional title
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Element attributes
    #[php(prop, name = "attributes")]
    pub attributes: Option<String>,
}

#[php_impl]
impl DjotLink {
    pub fn __construct(url: String, text: String, title: Option<String>, attributes: Option<String>) -> Self {
        Self {
            url,
            text,
            title,
            attributes,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Footnote")]
pub struct Footnote {
    /// Footnote label
    #[php(prop, name = "label")]
    pub label: String,
    /// Footnote content blocks
    pub content: Vec<FormattedBlock>,
}

#[php_impl]
impl Footnote {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_content(&self) -> Vec<FormattedBlock> {
        self.content.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DocumentStructure")]
pub struct DocumentStructure {
    /// All nodes in document/reading order.
    pub nodes: Vec<DocumentNode>,
    /// Origin format identifier (e.g. "docx", "pptx", "html", "pdf").
    ///
    /// Allows renderers to apply format-aware heuristics when converting
    /// the document tree to output formats.
    #[php(prop, name = "source_format")]
    pub source_format: Option<String>,
    /// Resolved relationships between nodes (footnote refs, citations, anchor links, etc.).
    ///
    /// Populated during derivation from the internal document representation.
    /// Empty when no relationships are detected.
    pub relationships: Vec<DocumentRelationship>,
}

#[php_impl]
impl DocumentStructure {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_nodes(&self) -> Vec<DocumentNode> {
        self.nodes.clone()
    }

    #[php(getter)]
    pub fn get_relationships(&self) -> Vec<DocumentRelationship> {
        self.relationships.clone()
    }

    pub fn push_node(&self, node: &DocumentNode) -> u32 {
        0
    }

    pub fn add_child(&self, parent: u32, child: u32) -> () {
        ()
    }

    pub fn validate(&self) -> PhpResult<()> {
        let core_self = kreuzberg::DocumentStructure {
            nodes: self.nodes.clone().into_iter().map(Into::into).collect(),
            source_format: self.source_format.clone(),
            relationships: self.relationships.clone().into_iter().map(Into::into).collect(),
        };
        let result = core_self
            .validate()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn body_roots(&self) -> String {
        String::from("[unimplemented: body_roots]")
    }

    pub fn furniture_roots(&self) -> String {
        String::from("[unimplemented: furniture_roots]")
    }

    pub fn get(&self, index: u32) -> Option<DocumentNode> {
        let core_self = kreuzberg::DocumentStructure {
            nodes: self.nodes.clone().into_iter().map(Into::into).collect(),
            source_format: self.source_format.clone(),
            relationships: self.relationships.clone().into_iter().map(Into::into).collect(),
        };
        core_self.get(kreuzberg::NodeIndex(index)).map(|v| v.clone().into())
    }

    pub fn len(&self) -> i64 {
        let core_self = kreuzberg::DocumentStructure {
            nodes: self.nodes.clone().into_iter().map(Into::into).collect(),
            source_format: self.source_format.clone(),
            relationships: self.relationships.clone().into_iter().map(Into::into).collect(),
        };
        core_self.len() as i64
    }

    pub fn is_empty(&self) -> bool {
        let core_self = kreuzberg::DocumentStructure {
            nodes: self.nodes.clone().into_iter().map(Into::into).collect(),
            source_format: self.source_format.clone(),
            relationships: self.relationships.clone().into_iter().map(Into::into).collect(),
        };
        core_self.is_empty()
    }

    pub fn with_capacity(capacity: i64) -> DocumentStructure {
        kreuzberg::DocumentStructure::with_capacity(capacity as usize).into()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> DocumentStructure {
        kreuzberg::DocumentStructure::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DocumentRelationship")]
pub struct DocumentRelationship {
    /// Source node index (the referencing node).
    #[php(prop, name = "source")]
    pub source: u32,
    /// Target node index (the referenced node).
    #[php(prop, name = "target")]
    pub target: u32,
    /// Semantic kind of the relationship.
    #[php(prop, name = "kind")]
    pub kind: String,
}

#[php_impl]
impl DocumentRelationship {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DocumentNode")]
pub struct DocumentNode {
    /// Deterministic identifier (hash of content + position).
    #[php(prop, name = "id")]
    pub id: String,
    /// Node content — tagged enum, type-specific data only.
    #[php(prop, name = "content")]
    pub content: String,
    /// Parent node index (`None` = root-level node).
    #[php(prop, name = "parent")]
    pub parent: Option<u32>,
    /// Child node indices in reading order.
    #[php(prop, name = "children")]
    pub children: Vec<u32>,
    /// Content layer classification.
    #[php(prop, name = "content_layer")]
    pub content_layer: String,
    /// Page number where this node starts (1-indexed).
    #[php(prop, name = "page")]
    pub page: Option<u32>,
    /// Page number where this node ends (for multi-page tables/sections).
    #[php(prop, name = "page_end")]
    pub page_end: Option<u32>,
    /// Bounding box in document coordinates.
    #[php(prop, name = "bbox")]
    pub bbox: Option<String>,
    /// Inline annotations (formatting, links) on this node's text content.
    ///
    /// Only meaningful for text-carrying nodes; empty for containers.
    pub annotations: Vec<TextAnnotation>,
    /// Format-specific key-value attributes.
    ///
    /// Extensible bag for data that doesn't warrant a typed field: CSS classes,
    /// LaTeX environment names, Excel cell formulas, slide layout names, etc.
    pub attributes: Option<HashMap<String, String>>,
}

#[php_impl]
impl DocumentNode {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_annotations(&self) -> Vec<TextAnnotation> {
        self.annotations.clone()
    }

    #[php(getter)]
    pub fn get_attributes(&self) -> Option<HashMap<String, String>> {
        self.attributes.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\GridCell")]
#[allow(clippy::similar_names)]
pub struct GridCell {
    /// Cell text content.
    #[php(prop, name = "content")]
    pub content: String,
    /// Zero-indexed row position.
    #[php(prop, name = "row")]
    pub row: u32,
    /// Zero-indexed column position.
    #[php(prop, name = "col")]
    pub col: u32,
    /// Number of rows this cell spans.
    #[php(prop, name = "row_span")]
    pub row_span: u32,
    /// Number of columns this cell spans.
    #[php(prop, name = "col_span")]
    pub col_span: u32,
    /// Whether this is a header cell.
    #[php(prop, name = "is_header")]
    pub is_header: bool,
    /// Bounding box for this cell (if available).
    #[php(prop, name = "bbox")]
    pub bbox: Option<String>,
}

#[php_impl]
impl GridCell {
    pub fn __construct(
        content: String,
        row: u32,
        col: u32,
        row_span: u32,
        col_span: u32,
        is_header: bool,
        bbox: Option<String>,
    ) -> Self {
        Self {
            content,
            row,
            col,
            row_span,
            col_span,
            is_header,
            bbox,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TextAnnotation")]
pub struct TextAnnotation {
    /// Start byte offset in the node's text content (inclusive).
    #[php(prop, name = "start")]
    pub start: u32,
    /// End byte offset in the node's text content (exclusive).
    #[php(prop, name = "end")]
    pub end: u32,
    /// Annotation type.
    #[php(prop, name = "kind")]
    pub kind: String,
}

#[php_impl]
impl TextAnnotation {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractionResult")]
pub struct ExtractionResult {
    #[php(prop, name = "content")]
    pub content: String,
    #[php(prop, name = "mime_type")]
    pub mime_type: String,
    pub metadata: Metadata,
    #[php(prop, name = "tables")]
    pub tables: Vec<String>,
    #[php(prop, name = "detected_languages")]
    pub detected_languages: Option<Vec<String>>,
    /// Text chunks when chunking is enabled.
    ///
    /// When chunking configuration is provided, the content is split into
    /// overlapping chunks for efficient processing. Each chunk contains the text,
    /// optional embeddings (if enabled), and metadata about its position.
    pub chunks: Option<Vec<Chunk>>,
    /// Extracted images from the document.
    ///
    /// When image extraction is enabled via `ImageExtractionConfig`, this field
    /// contains all images found in the document with their raw data and metadata.
    /// Each image may optionally contain a nested `ocr_result` if OCR was performed.
    pub images: Option<Vec<ExtractedImage>>,
    /// Per-page content when page extraction is enabled.
    ///
    /// When page extraction is configured, the document is split into per-page content
    /// with tables and images mapped to their respective pages.
    pub pages: Option<Vec<PageContent>>,
    /// Semantic elements when element-based result format is enabled.
    ///
    /// When result_format is set to ElementBased, this field contains semantic
    /// elements with type classification, unique identifiers, and metadata for
    /// Unstructured-compatible element-based processing.
    pub elements: Option<Vec<Element>>,
    /// Rich Djot content structure (when extracting Djot documents).
    ///
    /// When extracting Djot documents with structured extraction enabled,
    /// this field contains the full semantic structure including:
    /// - Block-level elements with nesting
    /// - Inline formatting with attributes
    /// - Links, images, footnotes
    /// - Math expressions
    /// - Complete attribute information
    ///
    /// The `content` field still contains plain text for backward compatibility.
    ///
    /// Always `None` for non-Djot documents.
    pub djot_content: Option<DjotContent>,
    /// OCR elements with full spatial and confidence metadata.
    ///
    /// When OCR is performed with element extraction enabled, this field contains
    /// the structured representation of detected text including:
    /// - Bounding geometry (rectangles or quadrilaterals)
    /// - Confidence scores (detection and recognition)
    /// - Rotation information
    /// - Hierarchical relationships (Tesseract only)
    ///
    /// This field preserves all metadata that would otherwise be lost when
    /// converting to plain text or markdown output formats.
    ///
    /// Only populated when `OcrElementConfig.include_elements` is true.
    pub ocr_elements: Option<Vec<OcrElement>>,
    /// Structured document tree (when document structure extraction is enabled).
    ///
    /// When `include_document_structure` is true in `ExtractionConfig`, this field
    /// contains the full hierarchical representation of the document including:
    /// - Heading-driven section nesting
    /// - Table grids with cell-level metadata
    /// - Content layer classification (body, header, footer, footnote)
    /// - Inline text annotations (formatting, links)
    /// - Bounding boxes and page numbers
    ///
    /// Independent of `result_format` — can be combined with Unified or ElementBased.
    pub document: Option<DocumentStructure>,
    /// Document quality score from quality analysis.
    ///
    /// A value between 0.0 and 1.0 indicating the overall text quality.
    /// Previously stored in `metadata.additional["quality_score"]`.
    #[php(prop, name = "quality_score")]
    pub quality_score: Option<f64>,
    /// Non-fatal warnings collected during processing pipeline stages.
    ///
    /// Captures errors from optional pipeline features (embedding, chunking,
    /// language detection, output formatting) that don't prevent extraction
    /// but may indicate degraded results.
    /// Previously stored as individual keys in `metadata.additional`.
    pub processing_warnings: Vec<ProcessingWarning>,
    /// PDF annotations extracted from the document.
    ///
    /// When annotation extraction is enabled via `PdfConfig::extract_annotations`,
    /// this field contains text notes, highlights, links, stamps, and other
    /// annotations found in PDF documents.
    pub annotations: Option<Vec<PdfAnnotation>>,
    /// Nested extraction results from archive contents.
    ///
    /// When extracting archives, each processable file inside produces its own
    /// full extraction result. Set to `None` for non-archive formats.
    /// Use `max_archive_depth` in config to control recursion depth.
    pub children: Option<Vec<ArchiveEntry>>,
    /// URIs/links discovered during document extraction.
    ///
    /// Contains hyperlinks, image references, citations, email addresses, and
    /// other URI-like references found in the document. Always extracted when
    /// present in the source document.
    pub uris: Option<Vec<Uri>>,
    /// Structured extraction output from LLM-based JSON schema extraction.
    ///
    /// When `structured_extraction` is configured in `ExtractionConfig`, the
    /// extracted document content is sent to a VLM with the provided JSON schema.
    /// The response is parsed and stored here as a JSON value matching the schema.
    pub structured_output: Option<String>,
    /// Code intelligence results from tree-sitter analysis.
    ///
    /// Populated when extracting source code files with the `tree-sitter` feature.
    /// Contains metrics, structural analysis, imports/exports, comments,
    /// docstrings, symbols, diagnostics, and optionally chunked code segments.
    #[php(prop, name = "code_intelligence")]
    pub code_intelligence: Option<String>,
    /// LLM token usage and cost data for all LLM calls made during this extraction.
    ///
    /// Contains one entry per LLM call. Multiple entries are produced when
    /// VLM OCR, structured extraction, and/or LLM embeddings all run during
    /// the same extraction.
    ///
    /// `None` when no LLM was used.
    pub llm_usage: Option<Vec<LlmUsage>>,
    /// Pre-rendered content in the requested output format.
    ///
    /// Populated during `derive_extraction_result` before tree derivation consumes
    /// element data. `apply_output_format` swaps this into `content` at the end
    /// of the pipeline, after post-processors have operated on plain text.
    #[php(prop, name = "formatted_content")]
    pub formatted_content: Option<String>,
    /// Structured hOCR document for the OCR+layout pipeline.
    ///
    /// When tesseract produces hOCR output, the parsed `InternalDocument` carries
    /// paragraph structure with bounding boxes and confidence scores. The layout
    /// classification step enriches these elements before final rendering.
    #[php(prop, name = "ocr_internal_document")]
    pub ocr_internal_document: Option<String>,
}

#[php_impl]
impl ExtractionResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> Metadata {
        self.metadata.clone()
    }

    #[php(getter)]
    pub fn get_chunks(&self) -> Option<Vec<Chunk>> {
        self.chunks.clone()
    }

    #[php(getter)]
    pub fn get_images(&self) -> Option<Vec<ExtractedImage>> {
        self.images.clone()
    }

    #[php(getter)]
    pub fn get_pages(&self) -> Option<Vec<PageContent>> {
        self.pages.clone()
    }

    #[php(getter)]
    pub fn get_elements(&self) -> Option<Vec<Element>> {
        self.elements.clone()
    }

    #[php(getter)]
    pub fn get_djot_content(&self) -> Option<DjotContent> {
        self.djot_content.clone()
    }

    #[php(getter)]
    pub fn get_ocr_elements(&self) -> Option<Vec<OcrElement>> {
        self.ocr_elements.clone()
    }

    #[php(getter)]
    pub fn get_document(&self) -> Option<DocumentStructure> {
        self.document.clone()
    }

    #[php(getter)]
    pub fn get_processing_warnings(&self) -> Vec<ProcessingWarning> {
        self.processing_warnings.clone()
    }

    #[php(getter)]
    pub fn get_annotations(&self) -> Option<Vec<PdfAnnotation>> {
        self.annotations.clone()
    }

    #[php(getter)]
    pub fn get_children(&self) -> Option<Vec<ArchiveEntry>> {
        self.children.clone()
    }

    #[php(getter)]
    pub fn get_uris(&self) -> Option<Vec<Uri>> {
        self.uris.clone()
    }

    #[php(getter)]
    pub fn get_structured_output(&self) -> Option<String> {
        self.structured_output.clone()
    }

    #[php(getter)]
    pub fn get_llm_usage(&self) -> Option<Vec<LlmUsage>> {
        self.llm_usage.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ArchiveEntry")]
pub struct ArchiveEntry {
    /// Archive-relative file path (e.g. "folder/document.pdf").
    #[php(prop, name = "path")]
    pub path: String,
    /// Detected MIME type of the file.
    #[php(prop, name = "mime_type")]
    pub mime_type: String,
    /// Full extraction result for this file.
    pub result: ExtractionResult,
}

#[php_impl]
impl ArchiveEntry {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_result(&self) -> ExtractionResult {
        self.result.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ProcessingWarning")]
pub struct ProcessingWarning {
    /// The pipeline stage or feature that produced this warning
    /// (e.g., "embedding", "chunking", "language_detection", "output_format").
    #[php(prop, name = "source")]
    pub source: String,
    /// Human-readable description of what went wrong.
    #[php(prop, name = "message")]
    pub message: String,
}

#[php_impl]
impl ProcessingWarning {
    pub fn __construct(source: String, message: String) -> Self {
        Self { source, message }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\LlmUsage")]
pub struct LlmUsage {
    /// The LLM model identifier (e.g. "openai/gpt-4o", "anthropic/claude-sonnet-4-20250514").
    #[php(prop, name = "model")]
    pub model: String,
    /// The pipeline stage that triggered this LLM call
    /// (e.g. "vlm_ocr", "structured_extraction", "embeddings").
    #[php(prop, name = "source")]
    pub source: String,
    /// Number of input/prompt tokens consumed.
    #[php(prop, name = "input_tokens")]
    pub input_tokens: Option<i64>,
    /// Number of output/completion tokens generated.
    #[php(prop, name = "output_tokens")]
    pub output_tokens: Option<i64>,
    /// Total tokens (input + output).
    #[php(prop, name = "total_tokens")]
    pub total_tokens: Option<i64>,
    /// Estimated cost in USD based on the provider's published pricing.
    #[php(prop, name = "estimated_cost")]
    pub estimated_cost: Option<f64>,
    /// Why the model stopped generating (e.g. "stop", "length", "content_filter").
    #[php(prop, name = "finish_reason")]
    pub finish_reason: Option<String>,
}

#[php_impl]
impl LlmUsage {
    pub fn __construct(
        model: Option<String>,
        source: Option<String>,
        input_tokens: Option<i64>,
        output_tokens: Option<i64>,
        total_tokens: Option<i64>,
        estimated_cost: Option<f64>,
        finish_reason: Option<String>,
    ) -> Self {
        Self {
            model: model.unwrap_or_default(),
            source: source.unwrap_or_default(),
            input_tokens,
            output_tokens,
            total_tokens,
            estimated_cost,
            finish_reason,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Chunk")]
pub struct Chunk {
    /// The text content of this chunk.
    #[php(prop, name = "content")]
    pub content: String,
    /// Semantic structural classification of this chunk.
    ///
    /// Assigned by the heuristic classifier based on content patterns and
    /// heading context. Defaults to `ChunkType::Unknown` when no rule matches.
    #[php(prop, name = "chunk_type")]
    pub chunk_type: String,
    /// Optional embedding vector for this chunk.
    ///
    /// Only populated when `EmbeddingConfig` is provided in chunking configuration.
    /// The dimensionality depends on the chosen embedding model.
    #[php(prop, name = "embedding")]
    pub embedding: Option<Vec<f32>>,
    /// Metadata about this chunk's position and properties.
    pub metadata: ChunkMetadata,
}

#[php_impl]
impl Chunk {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> ChunkMetadata {
        self.metadata.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HeadingContext")]
pub struct HeadingContext {
    /// The heading hierarchy from document root to this chunk's section.
    /// Index 0 is the outermost (h1), last element is the most specific.
    pub headings: Vec<HeadingLevel>,
}

#[php_impl]
impl HeadingContext {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_headings(&self) -> Vec<HeadingLevel> {
        self.headings.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HeadingLevel")]
pub struct HeadingLevel {
    /// Heading depth (1 = h1, 2 = h2, etc.)
    #[php(prop, name = "level")]
    pub level: u8,
    /// The text content of the heading.
    #[php(prop, name = "text")]
    pub text: String,
}

#[php_impl]
impl HeadingLevel {
    pub fn __construct(level: u8, text: String) -> Self {
        Self { level, text }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ChunkMetadata")]
pub struct ChunkMetadata {
    /// Byte offset where this chunk starts in the original text (UTF-8 valid boundary).
    #[php(prop, name = "byte_start")]
    pub byte_start: i64,
    /// Byte offset where this chunk ends in the original text (UTF-8 valid boundary).
    #[php(prop, name = "byte_end")]
    pub byte_end: i64,
    /// Number of tokens in this chunk (if available).
    ///
    /// This is calculated by the embedding model's tokenizer if embeddings are enabled.
    #[php(prop, name = "token_count")]
    pub token_count: Option<i64>,
    /// Zero-based index of this chunk in the document.
    #[php(prop, name = "chunk_index")]
    pub chunk_index: i64,
    /// Total number of chunks in the document.
    #[php(prop, name = "total_chunks")]
    pub total_chunks: i64,
    /// First page number this chunk spans (1-indexed).
    ///
    /// Only populated when page tracking is enabled in extraction configuration.
    #[php(prop, name = "first_page")]
    pub first_page: Option<i64>,
    /// Last page number this chunk spans (1-indexed, equal to first_page for single-page chunks).
    ///
    /// Only populated when page tracking is enabled in extraction configuration.
    #[php(prop, name = "last_page")]
    pub last_page: Option<i64>,
    /// Heading context when using Markdown chunker.
    ///
    /// Contains the heading hierarchy this chunk falls under.
    /// Only populated when `ChunkerType::Markdown` is used.
    pub heading_context: Option<HeadingContext>,
}

#[php_impl]
impl ChunkMetadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_heading_context(&self) -> Option<HeadingContext> {
        self.heading_context.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractedImage")]
pub struct ExtractedImage {
    /// Raw image data (PNG, JPEG, WebP, etc. bytes).
    /// Uses `bytes::Bytes` for cheap cloning of large buffers.
    pub data: Vec<u8>,
    /// Image format (e.g., "jpeg", "png", "webp")
    /// Uses Cow<'static, str> to avoid allocation for static literals.
    #[php(prop, name = "format")]
    pub format: String,
    /// Zero-indexed position of this image in the document/page
    #[php(prop, name = "image_index")]
    pub image_index: i64,
    /// Page/slide number where image was found (1-indexed)
    #[php(prop, name = "page_number")]
    pub page_number: Option<i64>,
    /// Image width in pixels
    #[php(prop, name = "width")]
    pub width: Option<u32>,
    /// Image height in pixels
    #[php(prop, name = "height")]
    pub height: Option<u32>,
    /// Colorspace information (e.g., "RGB", "CMYK", "Gray")
    #[php(prop, name = "colorspace")]
    pub colorspace: Option<String>,
    /// Bits per color component (e.g., 8, 16)
    #[php(prop, name = "bits_per_component")]
    pub bits_per_component: Option<u32>,
    /// Whether this image is a mask image
    #[php(prop, name = "is_mask")]
    pub is_mask: bool,
    /// Optional description of the image
    #[php(prop, name = "description")]
    pub description: Option<String>,
    /// Nested OCR extraction result (if image was OCRed)
    ///
    /// When OCR is performed on this image, the result is embedded here
    /// rather than in a separate collection, making the relationship explicit.
    pub ocr_result: Option<ExtractionResult>,
    /// Bounding box of the image on the page (PDF coordinates: x0=left, y0=bottom, x1=right, y1=top).
    /// Only populated for PDF-extracted images when position data is available from pdfium.
    #[php(prop, name = "bounding_box")]
    pub bounding_box: Option<String>,
    /// Original source path of the image within the document archive (e.g., "media/image1.png" in DOCX).
    /// Used for rendering image references when the binary data is not extracted.
    #[php(prop, name = "source_path")]
    pub source_path: Option<String>,
}

#[php_impl]
impl ExtractedImage {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_data(&self) -> Vec<u8> {
        self.data.clone()
    }

    #[php(getter)]
    pub fn get_ocr_result(&self) -> Option<ExtractionResult> {
        self.ocr_result.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ElementMetadata")]
pub struct ElementMetadata {
    /// Page number (1-indexed)
    #[php(prop, name = "page_number")]
    pub page_number: Option<i64>,
    /// Source filename or document name
    #[php(prop, name = "filename")]
    pub filename: Option<String>,
    /// Bounding box coordinates if available
    #[php(prop, name = "coordinates")]
    pub coordinates: Option<String>,
    /// Position index in the element sequence
    #[php(prop, name = "element_index")]
    pub element_index: Option<i64>,
    /// Additional custom metadata
    pub additional: HashMap<String, String>,
}

#[php_impl]
impl ElementMetadata {
    pub fn __construct(
        additional: HashMap<String, String>,
        page_number: Option<i64>,
        filename: Option<String>,
        coordinates: Option<String>,
        element_index: Option<i64>,
    ) -> Self {
        Self {
            page_number,
            filename,
            coordinates,
            element_index,
            additional,
        }
    }

    #[php(getter)]
    pub fn get_additional(&self) -> HashMap<String, String> {
        self.additional.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Element")]
pub struct Element {
    /// Unique element identifier
    #[php(prop, name = "element_id")]
    pub element_id: String,
    /// Semantic type of this element
    #[php(prop, name = "element_type")]
    pub element_type: String,
    /// Text content of the element
    #[php(prop, name = "text")]
    pub text: String,
    /// Metadata about the element
    pub metadata: ElementMetadata,
}

#[php_impl]
impl Element {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> ElementMetadata {
        self.metadata.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExcelWorkbook")]
pub struct ExcelWorkbook {
    /// All sheets in the workbook
    pub sheets: Vec<ExcelSheet>,
    /// Workbook-level metadata (author, creation date, etc.)
    pub metadata: HashMap<String, String>,
}

#[php_impl]
impl ExcelWorkbook {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_sheets(&self) -> Vec<ExcelSheet> {
        self.sheets.clone()
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> HashMap<String, String> {
        self.metadata.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExcelSheet")]
#[allow(clippy::similar_names)]
pub struct ExcelSheet {
    /// Sheet name as it appears in Excel
    #[php(prop, name = "name")]
    pub name: String,
    /// Sheet content converted to Markdown tables
    #[php(prop, name = "markdown")]
    pub markdown: String,
    /// Number of rows
    #[php(prop, name = "row_count")]
    pub row_count: i64,
    /// Number of columns
    #[php(prop, name = "col_count")]
    pub col_count: i64,
    /// Total number of non-empty cells
    #[php(prop, name = "cell_count")]
    pub cell_count: i64,
    /// Pre-extracted table cells (2D vector of cell values)
    /// Populated during markdown generation to avoid re-parsing markdown.
    /// None for empty sheets.
    pub table_cells: Option<Vec<Vec<String>>>,
}

#[php_impl]
impl ExcelSheet {
    pub fn __construct(
        name: String,
        markdown: String,
        row_count: i64,
        col_count: i64,
        cell_count: i64,
        table_cells: Option<Vec<Vec<String>>>,
    ) -> Self {
        Self {
            name,
            markdown,
            row_count,
            col_count,
            cell_count,
            table_cells,
        }
    }

    #[php(getter)]
    pub fn get_table_cells(&self) -> Option<Vec<Vec<String>>> {
        self.table_cells.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\XmlExtractionResult")]
pub struct XmlExtractionResult {
    /// Extracted text content (XML structure filtered out)
    #[php(prop, name = "content")]
    pub content: String,
    /// Total number of XML elements processed
    #[php(prop, name = "element_count")]
    pub element_count: i64,
    /// List of unique element names found (sorted)
    #[php(prop, name = "unique_elements")]
    pub unique_elements: Vec<String>,
}

#[php_impl]
impl XmlExtractionResult {
    pub fn __construct(content: String, element_count: i64, unique_elements: Vec<String>) -> Self {
        Self {
            content,
            element_count,
            unique_elements,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TextExtractionResult")]
pub struct TextExtractionResult {
    /// Extracted text content
    #[php(prop, name = "content")]
    pub content: String,
    /// Number of lines
    #[php(prop, name = "line_count")]
    pub line_count: i64,
    /// Number of words
    #[php(prop, name = "word_count")]
    pub word_count: i64,
    /// Number of characters
    #[php(prop, name = "character_count")]
    pub character_count: i64,
    /// Markdown headers (text only, Markdown files only)
    #[php(prop, name = "headers")]
    pub headers: Option<Vec<String>>,
    /// Markdown links as (text, URL) tuples (Markdown files only)
    #[php(prop, name = "links")]
    pub links: Option<Vec<String>>,
    /// Code blocks as (language, code) tuples (Markdown files only)
    #[php(prop, name = "code_blocks")]
    pub code_blocks: Option<Vec<String>>,
}

#[php_impl]
impl TextExtractionResult {
    pub fn __construct(
        content: String,
        line_count: i64,
        word_count: i64,
        character_count: i64,
        headers: Option<Vec<String>>,
        links: Option<Vec<String>>,
        code_blocks: Option<Vec<String>>,
    ) -> Self {
        Self {
            content,
            line_count,
            word_count,
            character_count,
            headers,
            links,
            code_blocks,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PptxExtractionResult")]
pub struct PptxExtractionResult {
    /// Extracted text content from all slides
    #[php(prop, name = "content")]
    pub content: String,
    /// Presentation metadata
    pub metadata: PptxMetadata,
    /// Total number of slides
    #[php(prop, name = "slide_count")]
    pub slide_count: i64,
    /// Total number of embedded images
    #[php(prop, name = "image_count")]
    pub image_count: i64,
    /// Total number of tables
    #[php(prop, name = "table_count")]
    pub table_count: i64,
    /// Extracted images from the presentation
    pub images: Vec<ExtractedImage>,
    /// Slide structure with boundaries (when page tracking is enabled)
    pub page_structure: Option<PageStructure>,
    /// Per-slide content (when page tracking is enabled)
    pub page_contents: Option<Vec<PageContent>>,
    /// Structured document representation
    pub document: Option<DocumentStructure>,
    /// Hyperlinks discovered in slides as (url, optional_label) pairs.
    #[php(prop, name = "hyperlinks")]
    pub hyperlinks: Vec<String>,
    /// Office metadata extracted from docProps/core.xml and docProps/app.xml.
    ///
    /// Contains keys like "title", "author", "created_by", "subject", "keywords",
    /// "modified_by", "created_at", "modified_at", etc.
    pub office_metadata: HashMap<String, String>,
}

#[php_impl]
impl PptxExtractionResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> PptxMetadata {
        self.metadata.clone()
    }

    #[php(getter)]
    pub fn get_images(&self) -> Vec<ExtractedImage> {
        self.images.clone()
    }

    #[php(getter)]
    pub fn get_page_structure(&self) -> Option<PageStructure> {
        self.page_structure.clone()
    }

    #[php(getter)]
    pub fn get_page_contents(&self) -> Option<Vec<PageContent>> {
        self.page_contents.clone()
    }

    #[php(getter)]
    pub fn get_document(&self) -> Option<DocumentStructure> {
        self.document.clone()
    }

    #[php(getter)]
    pub fn get_office_metadata(&self) -> HashMap<String, String> {
        self.office_metadata.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmailExtractionResult")]
#[allow(clippy::similar_names)]
pub struct EmailExtractionResult {
    /// Email subject line
    #[php(prop, name = "subject")]
    pub subject: Option<String>,
    /// Sender email address
    #[php(prop, name = "from_email")]
    pub from_email: Option<String>,
    /// Primary recipient email addresses
    #[php(prop, name = "to_emails")]
    pub to_emails: Vec<String>,
    /// CC recipient email addresses
    #[php(prop, name = "cc_emails")]
    pub cc_emails: Vec<String>,
    /// BCC recipient email addresses
    #[php(prop, name = "bcc_emails")]
    pub bcc_emails: Vec<String>,
    /// Email date/timestamp
    #[php(prop, name = "date")]
    pub date: Option<String>,
    /// Message-ID header value
    #[php(prop, name = "message_id")]
    pub message_id: Option<String>,
    /// Plain text version of the email body
    #[php(prop, name = "plain_text")]
    pub plain_text: Option<String>,
    /// HTML version of the email body
    #[php(prop, name = "html_content")]
    pub html_content: Option<String>,
    /// Cleaned/processed text content
    #[php(prop, name = "cleaned_text")]
    pub cleaned_text: String,
    /// List of email attachments
    pub attachments: Vec<EmailAttachment>,
    /// Additional email headers and metadata
    pub metadata: HashMap<String, String>,
}

#[php_impl]
impl EmailExtractionResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_attachments(&self) -> Vec<EmailAttachment> {
        self.attachments.clone()
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> HashMap<String, String> {
        self.metadata.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmailAttachment")]
pub struct EmailAttachment {
    /// Attachment name (from Content-Disposition header)
    #[php(prop, name = "name")]
    pub name: Option<String>,
    /// Filename of the attachment
    #[php(prop, name = "filename")]
    pub filename: Option<String>,
    /// MIME type of the attachment
    #[php(prop, name = "mime_type")]
    pub mime_type: Option<String>,
    /// Size in bytes
    #[php(prop, name = "size")]
    pub size: Option<i64>,
    /// Whether this attachment is an image
    #[php(prop, name = "is_image")]
    pub is_image: bool,
    /// Attachment data (if extracted).
    /// Uses `bytes::Bytes` for cheap cloning of large buffers.
    pub data: Option<Vec<u8>>,
}

#[php_impl]
impl EmailAttachment {
    pub fn __construct(
        is_image: bool,
        name: Option<String>,
        filename: Option<String>,
        mime_type: Option<String>,
        size: Option<i64>,
        data: Option<Vec<u8>>,
    ) -> Self {
        Self {
            name,
            filename,
            mime_type,
            size,
            is_image,
            data,
        }
    }

    #[php(getter)]
    pub fn get_data(&self) -> Option<Vec<u8>> {
        self.data.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrExtractionResult")]
pub struct OcrExtractionResult {
    /// Recognized text content
    #[php(prop, name = "content")]
    pub content: String,
    /// Original MIME type of the processed image
    #[php(prop, name = "mime_type")]
    pub mime_type: String,
    /// OCR processing metadata (confidence scores, language, etc.)
    pub metadata: HashMap<String, String>,
    /// Tables detected and extracted via OCR
    pub tables: Vec<OcrTable>,
    /// Structured OCR elements with bounding boxes and confidence scores.
    /// Available when TSV output is requested or table detection is enabled.
    pub ocr_elements: Option<Vec<OcrElement>>,
    /// Structured document produced from hOCR parsing.
    /// Carries paragraph structure, bounding boxes, and confidence scores
    /// that the flattened `content` string discards.
    #[php(prop, name = "internal_document")]
    pub internal_document: Option<String>,
}

#[php_impl]
impl OcrExtractionResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_metadata(&self) -> HashMap<String, String> {
        self.metadata.clone()
    }

    #[php(getter)]
    pub fn get_tables(&self) -> Vec<OcrTable> {
        self.tables.clone()
    }

    #[php(getter)]
    pub fn get_ocr_elements(&self) -> Option<Vec<OcrElement>> {
        self.ocr_elements.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrTable")]
pub struct OcrTable {
    /// Table cells as a 2D vector (rows × columns)
    pub cells: Vec<Vec<String>>,
    /// Markdown representation of the table
    #[php(prop, name = "markdown")]
    pub markdown: String,
    /// Page number where the table was found (1-indexed)
    #[php(prop, name = "page_number")]
    pub page_number: i64,
    /// Bounding box of the table in pixel coordinates (from OCR word positions).
    pub bounding_box: Option<OcrTableBoundingBox>,
}

#[php_impl]
impl OcrTable {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_cells(&self) -> Vec<Vec<String>> {
        self.cells.clone()
    }

    #[php(getter)]
    pub fn get_bounding_box(&self) -> Option<OcrTableBoundingBox> {
        self.bounding_box.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrTableBoundingBox")]
pub struct OcrTableBoundingBox {
    /// Left x-coordinate (pixels)
    #[php(prop, name = "left")]
    pub left: u32,
    /// Top y-coordinate (pixels)
    #[php(prop, name = "top")]
    pub top: u32,
    /// Right x-coordinate (pixels)
    #[php(prop, name = "right")]
    pub right: u32,
    /// Bottom y-coordinate (pixels)
    #[php(prop, name = "bottom")]
    pub bottom: u32,
}

#[php_impl]
impl OcrTableBoundingBox {
    pub fn __construct(left: u32, top: u32, right: u32, bottom: u32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ImagePreprocessingConfig")]
pub struct ImagePreprocessingConfig {
    /// Target DPI for the image (300 is standard, 600 for small text).
    #[php(prop, name = "target_dpi")]
    pub target_dpi: i32,
    /// Auto-detect and correct image rotation.
    #[php(prop, name = "auto_rotate")]
    pub auto_rotate: bool,
    /// Correct skew (tilted images).
    #[php(prop, name = "deskew")]
    pub deskew: bool,
    /// Remove noise from the image.
    #[php(prop, name = "denoise")]
    pub denoise: bool,
    /// Enhance contrast for better text visibility.
    #[php(prop, name = "contrast_enhance")]
    pub contrast_enhance: bool,
    /// Binarization method: "otsu", "sauvola", "adaptive".
    #[php(prop, name = "binarization_method")]
    pub binarization_method: String,
    /// Invert colors (white text on black → black on white).
    #[php(prop, name = "invert_colors")]
    pub invert_colors: bool,
}

#[php_impl]
impl ImagePreprocessingConfig {
    pub fn __construct(
        target_dpi: Option<i32>,
        auto_rotate: Option<bool>,
        deskew: Option<bool>,
        denoise: Option<bool>,
        contrast_enhance: Option<bool>,
        binarization_method: Option<String>,
        invert_colors: Option<bool>,
    ) -> Self {
        Self {
            target_dpi: target_dpi.unwrap_or(300),
            auto_rotate: auto_rotate.unwrap_or(true),
            deskew: deskew.unwrap_or(true),
            denoise: denoise.unwrap_or(false),
            contrast_enhance: contrast_enhance.unwrap_or(false),
            binarization_method: binarization_method.unwrap_or("otsu".to_string()),
            invert_colors: invert_colors.unwrap_or(false),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> ImagePreprocessingConfig {
        kreuzberg::ImagePreprocessingConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TesseractConfig")]
#[allow(clippy::similar_names)]
pub struct TesseractConfig {
    /// Language code (e.g., "eng", "deu", "fra")
    #[php(prop, name = "language")]
    pub language: String,
    /// Page Segmentation Mode (0-13).
    ///
    /// Common values:
    /// - 3: Fully automatic page segmentation (default)
    /// - 6: Assume a single uniform block of text
    /// - 11: Sparse text with no particular order
    #[php(prop, name = "psm")]
    pub psm: i32,
    /// Output format ("text" or "markdown")
    #[php(prop, name = "output_format")]
    pub output_format: String,
    /// OCR Engine Mode (0-3).
    ///
    /// - 0: Legacy engine only
    /// - 1: Neural nets (LSTM) only (usually best)
    /// - 2: Legacy + LSTM
    /// - 3: Default (based on what's available)
    #[php(prop, name = "oem")]
    pub oem: i32,
    /// Minimum confidence threshold (0.0-100.0).
    ///
    /// Words with confidence below this threshold may be rejected or flagged.
    #[php(prop, name = "min_confidence")]
    pub min_confidence: f64,
    /// Image preprocessing configuration.
    ///
    /// Controls how images are preprocessed before OCR. Can significantly
    /// improve quality for scanned documents or low-quality images.
    pub preprocessing: Option<ImagePreprocessingConfig>,
    /// Enable automatic table detection and reconstruction
    #[php(prop, name = "enable_table_detection")]
    pub enable_table_detection: bool,
    /// Minimum confidence threshold for table detection (0.0-1.0)
    #[php(prop, name = "table_min_confidence")]
    pub table_min_confidence: f64,
    /// Column threshold for table detection (pixels)
    #[php(prop, name = "table_column_threshold")]
    pub table_column_threshold: i32,
    /// Row threshold ratio for table detection (0.0-1.0)
    #[php(prop, name = "table_row_threshold_ratio")]
    pub table_row_threshold_ratio: f64,
    /// Enable OCR result caching
    #[php(prop, name = "use_cache")]
    pub use_cache: bool,
    /// Use pre-adapted templates for character classification
    #[php(prop, name = "classify_use_pre_adapted_templates")]
    pub classify_use_pre_adapted_templates: bool,
    /// Enable N-gram language model
    #[php(prop, name = "language_model_ngram_on")]
    pub language_model_ngram_on: bool,
    /// Don't reject good words during block-level processing
    #[php(prop, name = "tessedit_dont_blkrej_good_wds")]
    pub tessedit_dont_blkrej_good_wds: bool,
    /// Don't reject good words during row-level processing
    #[php(prop, name = "tessedit_dont_rowrej_good_wds")]
    pub tessedit_dont_rowrej_good_wds: bool,
    /// Enable dictionary correction
    #[php(prop, name = "tessedit_enable_dict_correction")]
    pub tessedit_enable_dict_correction: bool,
    /// Whitelist of allowed characters (empty = all allowed)
    #[php(prop, name = "tessedit_char_whitelist")]
    pub tessedit_char_whitelist: String,
    /// Blacklist of forbidden characters (empty = none forbidden)
    #[php(prop, name = "tessedit_char_blacklist")]
    pub tessedit_char_blacklist: String,
    /// Use primary language params model
    #[php(prop, name = "tessedit_use_primary_params_model")]
    pub tessedit_use_primary_params_model: bool,
    /// Variable-width space detection
    #[php(prop, name = "textord_space_size_is_variable")]
    pub textord_space_size_is_variable: bool,
    /// Use adaptive thresholding method
    #[php(prop, name = "thresholding_method")]
    pub thresholding_method: bool,
}

#[php_impl]
impl TesseractConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_preprocessing(&self) -> Option<ImagePreprocessingConfig> {
        self.preprocessing.clone()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> TesseractConfig {
        kreuzberg::TesseractConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ImagePreprocessingMetadata")]
pub struct ImagePreprocessingMetadata {
    /// Original image dimensions (width, height) in pixels
    #[php(prop, name = "original_dimensions")]
    pub original_dimensions: String,
    /// Original image DPI (horizontal, vertical)
    #[php(prop, name = "original_dpi")]
    pub original_dpi: String,
    /// Target DPI from configuration
    #[php(prop, name = "target_dpi")]
    pub target_dpi: i32,
    /// Scaling factor applied to the image
    #[php(prop, name = "scale_factor")]
    pub scale_factor: f64,
    /// Whether DPI was auto-adjusted based on content
    #[php(prop, name = "auto_adjusted")]
    pub auto_adjusted: bool,
    /// Final DPI after processing
    #[php(prop, name = "final_dpi")]
    pub final_dpi: i32,
    /// New dimensions after resizing (if resized)
    #[php(prop, name = "new_dimensions")]
    pub new_dimensions: Option<String>,
    /// Resampling algorithm used ("LANCZOS3", "CATMULLROM", etc.)
    #[php(prop, name = "resample_method")]
    pub resample_method: String,
    /// Whether dimensions were clamped to max_image_dimension
    #[php(prop, name = "dimension_clamped")]
    pub dimension_clamped: bool,
    /// Calculated optimal DPI (if auto_adjust_dpi enabled)
    #[php(prop, name = "calculated_dpi")]
    pub calculated_dpi: Option<i32>,
    /// Whether resize was skipped (dimensions already optimal)
    #[php(prop, name = "skipped_resize")]
    pub skipped_resize: bool,
    /// Error message if resize failed
    #[php(prop, name = "resize_error")]
    pub resize_error: Option<String>,
}

#[php_impl]
impl ImagePreprocessingMetadata {
    pub fn __construct(
        original_dimensions: String,
        original_dpi: String,
        target_dpi: i32,
        scale_factor: f64,
        auto_adjusted: bool,
        final_dpi: i32,
        resample_method: String,
        dimension_clamped: bool,
        skipped_resize: bool,
        new_dimensions: Option<String>,
        calculated_dpi: Option<i32>,
        resize_error: Option<String>,
    ) -> Self {
        Self {
            original_dimensions,
            original_dpi,
            target_dpi,
            scale_factor,
            auto_adjusted,
            final_dpi,
            new_dimensions,
            resample_method,
            dimension_clamped,
            calculated_dpi,
            skipped_resize,
            resize_error,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Metadata")]
#[allow(clippy::similar_names)]
pub struct Metadata {
    /// Document title
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Document subject or description
    #[php(prop, name = "subject")]
    pub subject: Option<String>,
    /// Primary author(s) - always Vec for consistency
    #[php(prop, name = "authors")]
    pub authors: Option<Vec<String>>,
    /// Keywords/tags - always Vec for consistency
    #[php(prop, name = "keywords")]
    pub keywords: Option<Vec<String>>,
    /// Primary language (ISO 639 code)
    #[php(prop, name = "language")]
    pub language: Option<String>,
    /// Creation timestamp (ISO 8601 format)
    #[php(prop, name = "created_at")]
    pub created_at: Option<String>,
    /// Last modification timestamp (ISO 8601 format)
    #[php(prop, name = "modified_at")]
    pub modified_at: Option<String>,
    /// User who created the document
    #[php(prop, name = "created_by")]
    pub created_by: Option<String>,
    /// User who last modified the document
    #[php(prop, name = "modified_by")]
    pub modified_by: Option<String>,
    /// Page/slide/sheet structure with boundaries
    pub pages: Option<PageStructure>,
    /// Format-specific metadata (discriminated union)
    ///
    /// Contains detailed metadata specific to the document format.
    /// Serializes with a `format_type` discriminator field.
    #[php(prop, name = "format")]
    pub format: Option<String>,
    /// Image preprocessing metadata (when OCR preprocessing was applied)
    pub image_preprocessing: Option<ImagePreprocessingMetadata>,
    /// JSON schema (for structured data extraction)
    pub json_schema: Option<String>,
    /// Error metadata (for batch operations)
    pub error: Option<ErrorMetadata>,
    /// Extraction duration in milliseconds (for benchmarking).
    ///
    /// This field is populated by batch extraction to provide per-file timing
    /// information. It's `None` for single-file extraction (which uses external timing).
    #[php(prop, name = "extraction_duration_ms")]
    pub extraction_duration_ms: Option<i64>,
    /// Document category (from frontmatter or classification).
    #[php(prop, name = "category")]
    pub category: Option<String>,
    /// Document tags (from frontmatter).
    #[php(prop, name = "tags")]
    pub tags: Option<Vec<String>>,
    /// Document version string (from frontmatter).
    #[php(prop, name = "document_version")]
    pub document_version: Option<String>,
    /// Abstract or summary text (from frontmatter).
    #[php(prop, name = "abstract_text")]
    pub abstract_text: Option<String>,
    /// Output format identifier (e.g., "markdown", "html", "text").
    ///
    /// Set by the output format pipeline stage when format conversion is applied.
    /// Previously stored in `metadata.additional["output_format"]`.
    #[php(prop, name = "output_format")]
    pub output_format: Option<String>,
    /// Additional custom fields from postprocessors.
    ///
    /// **Deprecated**: Prefer using typed fields on `ExtractionResult` and `Metadata`
    /// instead of inserting into this map. Typed fields provide better cross-language
    /// compatibility and type safety. This field will be removed in a future major version.
    ///
    /// This flattened map allows Python/TypeScript postprocessors to add
    /// arbitrary fields (entity extraction, keyword extraction, etc.).
    /// Fields are merged at the root level during serialization.
    /// Uses `Cow<'static, str>` keys so static string keys avoid allocation.
    #[php(prop, name = "additional")]
    pub additional: String,
}

#[php_impl]
impl Metadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_pages(&self) -> Option<PageStructure> {
        self.pages.clone()
    }

    #[php(getter)]
    pub fn get_image_preprocessing(&self) -> Option<ImagePreprocessingMetadata> {
        self.image_preprocessing.clone()
    }

    #[php(getter)]
    pub fn get_json_schema(&self) -> Option<String> {
        self.json_schema.clone()
    }

    #[php(getter)]
    pub fn get_error(&self) -> Option<ErrorMetadata> {
        self.error.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExcelMetadata")]
pub struct ExcelMetadata {
    /// Total number of sheets in the workbook
    #[php(prop, name = "sheet_count")]
    pub sheet_count: i64,
    /// Names of all sheets in order
    #[php(prop, name = "sheet_names")]
    pub sheet_names: Vec<String>,
}

#[php_impl]
impl ExcelMetadata {
    pub fn __construct(sheet_count: Option<i64>, sheet_names: Option<Vec<String>>) -> Self {
        Self {
            sheet_count: sheet_count.unwrap_or_default(),
            sheet_names: sheet_names.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmailMetadata")]
#[allow(clippy::similar_names)]
pub struct EmailMetadata {
    /// Sender's email address
    #[php(prop, name = "from_email")]
    pub from_email: Option<String>,
    /// Sender's display name
    #[php(prop, name = "from_name")]
    pub from_name: Option<String>,
    /// Primary recipients
    #[php(prop, name = "to_emails")]
    pub to_emails: Vec<String>,
    /// CC recipients
    #[php(prop, name = "cc_emails")]
    pub cc_emails: Vec<String>,
    /// BCC recipients
    #[php(prop, name = "bcc_emails")]
    pub bcc_emails: Vec<String>,
    /// Message-ID header value
    #[php(prop, name = "message_id")]
    pub message_id: Option<String>,
    /// List of attachment filenames
    #[php(prop, name = "attachments")]
    pub attachments: Vec<String>,
}

#[php_impl]
impl EmailMetadata {
    pub fn __construct(
        from_email: Option<String>,
        from_name: Option<String>,
        to_emails: Option<Vec<String>>,
        cc_emails: Option<Vec<String>>,
        bcc_emails: Option<Vec<String>>,
        message_id: Option<String>,
        attachments: Option<Vec<String>>,
    ) -> Self {
        Self {
            from_email,
            from_name,
            to_emails: to_emails.unwrap_or_default(),
            cc_emails: cc_emails.unwrap_or_default(),
            bcc_emails: bcc_emails.unwrap_or_default(),
            message_id,
            attachments: attachments.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ArchiveMetadata")]
pub struct ArchiveMetadata {
    /// Archive format ("ZIP", "TAR", "7Z", etc.)
    #[php(prop, name = "format")]
    pub format: String,
    /// Total number of files in the archive
    #[php(prop, name = "file_count")]
    pub file_count: i64,
    /// List of file paths within the archive
    #[php(prop, name = "file_list")]
    pub file_list: Vec<String>,
    /// Total uncompressed size in bytes
    #[php(prop, name = "total_size")]
    pub total_size: i64,
    /// Compressed size in bytes (if available)
    #[php(prop, name = "compressed_size")]
    pub compressed_size: Option<i64>,
}

#[php_impl]
impl ArchiveMetadata {
    pub fn __construct(
        format: Option<String>,
        file_count: Option<i64>,
        file_list: Option<Vec<String>>,
        total_size: Option<i64>,
        compressed_size: Option<i64>,
    ) -> Self {
        Self {
            format: format.unwrap_or_default(),
            file_count: file_count.unwrap_or_default(),
            file_list: file_list.unwrap_or_default(),
            total_size: total_size.unwrap_or_default(),
            compressed_size,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\XmlMetadata")]
pub struct XmlMetadata {
    /// Total number of XML elements processed
    #[php(prop, name = "element_count")]
    pub element_count: i64,
    /// List of unique element tag names (sorted)
    #[php(prop, name = "unique_elements")]
    pub unique_elements: Vec<String>,
}

#[php_impl]
impl XmlMetadata {
    pub fn __construct(element_count: Option<i64>, unique_elements: Option<Vec<String>>) -> Self {
        Self {
            element_count: element_count.unwrap_or_default(),
            unique_elements: unique_elements.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\TextMetadata")]
pub struct TextMetadata {
    /// Number of lines in the document
    #[php(prop, name = "line_count")]
    pub line_count: i64,
    /// Number of words
    #[php(prop, name = "word_count")]
    pub word_count: i64,
    /// Number of characters
    #[php(prop, name = "character_count")]
    pub character_count: i64,
    /// Markdown headers (headings text only, for Markdown files)
    #[php(prop, name = "headers")]
    pub headers: Option<Vec<String>>,
    /// Markdown links as (text, url) tuples (for Markdown files)
    #[php(prop, name = "links")]
    pub links: Option<Vec<String>>,
    /// Code blocks as (language, code) tuples (for Markdown files)
    #[php(prop, name = "code_blocks")]
    pub code_blocks: Option<Vec<String>>,
}

#[php_impl]
impl TextMetadata {
    pub fn __construct(
        line_count: Option<i64>,
        word_count: Option<i64>,
        character_count: Option<i64>,
        headers: Option<Vec<String>>,
        links: Option<Vec<String>>,
        code_blocks: Option<Vec<String>>,
    ) -> Self {
        Self {
            line_count: line_count.unwrap_or_default(),
            word_count: word_count.unwrap_or_default(),
            character_count: character_count.unwrap_or_default(),
            headers,
            links,
            code_blocks,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HeaderMetadata")]
pub struct HeaderMetadata {
    /// Header level: 1 (h1) through 6 (h6)
    #[php(prop, name = "level")]
    pub level: u8,
    /// Normalized text content of the header
    #[php(prop, name = "text")]
    pub text: String,
    /// HTML id attribute if present
    #[php(prop, name = "id")]
    pub id: Option<String>,
    /// Document tree depth at the header element
    #[php(prop, name = "depth")]
    pub depth: i64,
    /// Byte offset in original HTML document
    #[php(prop, name = "html_offset")]
    pub html_offset: i64,
}

#[php_impl]
impl HeaderMetadata {
    pub fn __construct(level: u8, text: String, depth: i64, html_offset: i64, id: Option<String>) -> Self {
        Self {
            level,
            text,
            id,
            depth,
            html_offset,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\LinkMetadata")]
pub struct LinkMetadata {
    /// The href URL value
    #[php(prop, name = "href")]
    pub href: String,
    /// Link text content (normalized)
    #[php(prop, name = "text")]
    pub text: String,
    /// Optional title attribute
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Link type classification
    #[php(prop, name = "link_type")]
    pub link_type: String,
    /// Rel attribute values
    #[php(prop, name = "rel")]
    pub rel: Vec<String>,
    /// Additional attributes as key-value pairs
    #[php(prop, name = "attributes")]
    pub attributes: Vec<String>,
}

#[php_impl]
impl LinkMetadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ImageMetadataType")]
pub struct ImageMetadataType {
    /// Image source (URL, data URI, or SVG content)
    #[php(prop, name = "src")]
    pub src: String,
    /// Alternative text from alt attribute
    #[php(prop, name = "alt")]
    pub alt: Option<String>,
    /// Title attribute
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Image dimensions as (width, height) if available
    #[php(prop, name = "dimensions")]
    pub dimensions: Option<String>,
    /// Image type classification
    #[php(prop, name = "image_type")]
    pub image_type: String,
    /// Additional attributes as key-value pairs
    #[php(prop, name = "attributes")]
    pub attributes: Vec<String>,
}

#[php_impl]
impl ImageMetadataType {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\StructuredData")]
pub struct StructuredData {
    /// Type of structured data
    #[php(prop, name = "data_type")]
    pub data_type: String,
    /// Raw JSON string representation
    #[php(prop, name = "raw_json")]
    pub raw_json: String,
    /// Schema type if detectable (e.g., "Article", "Event", "Product")
    #[php(prop, name = "schema_type")]
    pub schema_type: Option<String>,
}

#[php_impl]
impl StructuredData {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HtmlMetadata")]
pub struct HtmlMetadata {
    /// Document title from `<title>` tag
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Document description from `<meta name="description">` tag
    #[php(prop, name = "description")]
    pub description: Option<String>,
    /// Document keywords from `<meta name="keywords">` tag, split on commas
    #[php(prop, name = "keywords")]
    pub keywords: Vec<String>,
    /// Document author from `<meta name="author">` tag
    #[php(prop, name = "author")]
    pub author: Option<String>,
    /// Canonical URL from `<link rel="canonical">` tag
    #[php(prop, name = "canonical_url")]
    pub canonical_url: Option<String>,
    /// Base URL from `<base href="">` tag for resolving relative URLs
    #[php(prop, name = "base_href")]
    pub base_href: Option<String>,
    /// Document language from `lang` attribute
    #[php(prop, name = "language")]
    pub language: Option<String>,
    /// Document text direction from `dir` attribute
    #[php(prop, name = "text_direction")]
    pub text_direction: Option<String>,
    /// Open Graph metadata (og:* properties) for social media
    /// Keys like "title", "description", "image", "url", etc.
    pub open_graph: HashMap<String, String>,
    /// Twitter Card metadata (twitter:* properties)
    /// Keys like "card", "site", "creator", "title", "description", "image", etc.
    pub twitter_card: HashMap<String, String>,
    /// Additional meta tags not covered by specific fields
    /// Keys are meta name/property attributes, values are content
    pub meta_tags: HashMap<String, String>,
    /// Extracted header elements with hierarchy
    pub headers: Vec<HeaderMetadata>,
    /// Extracted hyperlinks with type classification
    pub links: Vec<LinkMetadata>,
    /// Extracted images with source and dimensions
    pub images: Vec<ImageMetadataType>,
    /// Extracted structured data blocks
    pub structured_data: Vec<StructuredData>,
}

#[php_impl]
impl HtmlMetadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_open_graph(&self) -> HashMap<String, String> {
        self.open_graph.clone()
    }

    #[php(getter)]
    pub fn get_twitter_card(&self) -> HashMap<String, String> {
        self.twitter_card.clone()
    }

    #[php(getter)]
    pub fn get_meta_tags(&self) -> HashMap<String, String> {
        self.meta_tags.clone()
    }

    #[php(getter)]
    pub fn get_headers(&self) -> Vec<HeaderMetadata> {
        self.headers.clone()
    }

    #[php(getter)]
    pub fn get_links(&self) -> Vec<LinkMetadata> {
        self.links.clone()
    }

    #[php(getter)]
    pub fn get_images(&self) -> Vec<ImageMetadataType> {
        self.images.clone()
    }

    #[php(getter)]
    pub fn get_structured_data(&self) -> Vec<StructuredData> {
        self.structured_data.clone()
    }

    pub fn is_empty(&self) -> bool {
        let core_self = kreuzberg::HtmlMetadata {
            title: self.title.clone(),
            description: self.description.clone(),
            keywords: self.keywords.clone(),
            author: self.author.clone(),
            canonical_url: self.canonical_url.clone(),
            base_href: self.base_href.clone(),
            language: self.language.clone(),
            text_direction: self.text_direction.as_deref().map(|s| match s {
                "LeftToRight" => kreuzberg::TextDirection::LeftToRight,
                "RightToLeft" => kreuzberg::TextDirection::RightToLeft,
                "Auto" => kreuzberg::TextDirection::Auto,
                _ => kreuzberg::TextDirection::LeftToRight,
            }),
            open_graph: self.open_graph.clone().into_iter().collect(),
            twitter_card: self.twitter_card.clone().into_iter().collect(),
            meta_tags: self.meta_tags.clone().into_iter().collect(),
            headers: self.headers.clone().into_iter().map(Into::into).collect(),
            links: self.links.clone().into_iter().map(Into::into).collect(),
            images: self.images.clone().into_iter().map(Into::into).collect(),
            structured_data: self.structured_data.clone().into_iter().map(Into::into).collect(),
        };
        core_self.is_empty()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from(metadata: &HtmlMetadata) -> HtmlMetadata {
        panic!("alef: from not auto-delegatable")
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrMetadata")]
#[allow(clippy::similar_names)]
pub struct OcrMetadata {
    /// OCR language code(s) used
    #[php(prop, name = "language")]
    pub language: String,
    /// Tesseract Page Segmentation Mode (PSM)
    #[php(prop, name = "psm")]
    pub psm: i32,
    /// Output format (e.g., "text", "hocr")
    #[php(prop, name = "output_format")]
    pub output_format: String,
    /// Number of tables detected
    #[php(prop, name = "table_count")]
    pub table_count: i64,
    #[php(prop, name = "table_rows")]
    pub table_rows: Option<i64>,
    #[php(prop, name = "table_cols")]
    pub table_cols: Option<i64>,
}

#[php_impl]
impl OcrMetadata {
    pub fn __construct(
        language: Option<String>,
        psm: Option<i32>,
        output_format: Option<String>,
        table_count: Option<i64>,
        table_rows: Option<i64>,
        table_cols: Option<i64>,
    ) -> Self {
        Self {
            language: language.unwrap_or_default(),
            psm: psm.unwrap_or_default(),
            output_format: output_format.unwrap_or_default(),
            table_count: table_count.unwrap_or_default(),
            table_rows,
            table_cols,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ErrorMetadata")]
pub struct ErrorMetadata {
    #[php(prop, name = "error_type")]
    pub error_type: String,
    #[php(prop, name = "message")]
    pub message: String,
}

#[php_impl]
impl ErrorMetadata {
    pub fn __construct(error_type: String, message: String) -> Self {
        Self { error_type, message }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PptxMetadata")]
pub struct PptxMetadata {
    /// Total number of slides in the presentation
    #[php(prop, name = "slide_count")]
    pub slide_count: i64,
    /// Names of slides (if available)
    #[php(prop, name = "slide_names")]
    pub slide_names: Vec<String>,
    /// Number of embedded images
    #[php(prop, name = "image_count")]
    pub image_count: Option<i64>,
    /// Number of tables
    #[php(prop, name = "table_count")]
    pub table_count: Option<i64>,
}

#[php_impl]
impl PptxMetadata {
    pub fn __construct(
        slide_count: Option<i64>,
        slide_names: Option<Vec<String>>,
        image_count: Option<i64>,
        table_count: Option<i64>,
    ) -> Self {
        Self {
            slide_count: slide_count.unwrap_or_default(),
            slide_names: slide_names.unwrap_or_default(),
            image_count,
            table_count,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DocxMetadata")]
pub struct DocxMetadata {
    /// Core properties from docProps/core.xml (Dublin Core metadata)
    ///
    /// Contains title, creator, subject, keywords, dates, etc.
    /// Shared format across DOCX/PPTX/XLSX documents.
    #[php(prop, name = "core_properties")]
    pub core_properties: Option<String>,
    /// Application properties from docProps/app.xml (Word-specific statistics)
    ///
    /// Contains word count, page count, paragraph count, editing time, etc.
    /// DOCX-specific variant of Office application properties.
    #[php(prop, name = "app_properties")]
    pub app_properties: Option<String>,
    /// Custom properties from docProps/custom.xml (user-defined properties)
    ///
    /// Contains key-value pairs defined by users or applications.
    /// Values can be strings, numbers, booleans, or dates.
    pub custom_properties: Option<HashMap<String, String>>,
}

#[php_impl]
impl DocxMetadata {
    pub fn __construct(
        core_properties: Option<String>,
        app_properties: Option<String>,
        custom_properties: Option<HashMap<String, String>>,
    ) -> Self {
        Self {
            core_properties,
            app_properties,
            custom_properties,
        }
    }

    #[php(getter)]
    pub fn get_custom_properties(&self) -> Option<HashMap<String, String>> {
        self.custom_properties.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\CsvMetadata")]
pub struct CsvMetadata {
    #[php(prop, name = "row_count")]
    pub row_count: i64,
    #[php(prop, name = "column_count")]
    pub column_count: i64,
    #[php(prop, name = "delimiter")]
    pub delimiter: Option<String>,
    #[php(prop, name = "has_header")]
    pub has_header: bool,
    #[php(prop, name = "column_types")]
    pub column_types: Option<Vec<String>>,
}

#[php_impl]
impl CsvMetadata {
    pub fn __construct(
        row_count: Option<i64>,
        column_count: Option<i64>,
        delimiter: Option<String>,
        has_header: Option<bool>,
        column_types: Option<Vec<String>>,
    ) -> Self {
        Self {
            row_count: row_count.unwrap_or_default(),
            column_count: column_count.unwrap_or_default(),
            delimiter,
            has_header: has_header.unwrap_or_default(),
            column_types,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\BibtexMetadata")]
pub struct BibtexMetadata {
    #[php(prop, name = "entry_count")]
    pub entry_count: i64,
    #[php(prop, name = "citation_keys")]
    pub citation_keys: Vec<String>,
    #[php(prop, name = "authors")]
    pub authors: Vec<String>,
    pub year_range: Option<YearRange>,
    pub entry_types: Option<HashMap<String, i64>>,
}

#[php_impl]
impl BibtexMetadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_year_range(&self) -> Option<YearRange> {
        self.year_range.clone()
    }

    #[php(getter)]
    pub fn get_entry_types(&self) -> Option<HashMap<String, i64>> {
        self.entry_types.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\CitationMetadata")]
pub struct CitationMetadata {
    #[php(prop, name = "citation_count")]
    pub citation_count: i64,
    #[php(prop, name = "format")]
    pub format: Option<String>,
    #[php(prop, name = "authors")]
    pub authors: Vec<String>,
    pub year_range: Option<YearRange>,
    #[php(prop, name = "dois")]
    pub dois: Vec<String>,
    #[php(prop, name = "keywords")]
    pub keywords: Vec<String>,
}

#[php_impl]
impl CitationMetadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_year_range(&self) -> Option<YearRange> {
        self.year_range.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\YearRange")]
#[allow(clippy::similar_names)]
pub struct YearRange {
    #[php(prop, name = "min")]
    pub min: Option<u32>,
    #[php(prop, name = "max")]
    pub max: Option<u32>,
    #[php(prop, name = "years")]
    pub years: Vec<u32>,
}

#[php_impl]
impl YearRange {
    pub fn __construct(years: Vec<u32>, min: Option<u32>, max: Option<u32>) -> Self {
        Self { min, max, years }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\FictionBookMetadata")]
pub struct FictionBookMetadata {
    #[php(prop, name = "genres")]
    pub genres: Vec<String>,
    #[php(prop, name = "sequences")]
    pub sequences: Vec<String>,
    #[php(prop, name = "annotation")]
    pub annotation: Option<String>,
}

#[php_impl]
impl FictionBookMetadata {
    pub fn __construct(
        genres: Option<Vec<String>>,
        sequences: Option<Vec<String>>,
        annotation: Option<String>,
    ) -> Self {
        Self {
            genres: genres.unwrap_or_default(),
            sequences: sequences.unwrap_or_default(),
            annotation,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DbfMetadata")]
pub struct DbfMetadata {
    #[php(prop, name = "record_count")]
    pub record_count: i64,
    #[php(prop, name = "field_count")]
    pub field_count: i64,
    pub fields: Vec<DbfFieldInfo>,
}

#[php_impl]
impl DbfMetadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_fields(&self) -> Vec<DbfFieldInfo> {
        self.fields.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DbfFieldInfo")]
pub struct DbfFieldInfo {
    #[php(prop, name = "name")]
    pub name: String,
    #[php(prop, name = "field_type")]
    pub field_type: String,
}

#[php_impl]
impl DbfFieldInfo {
    pub fn __construct(name: String, field_type: String) -> Self {
        Self { name, field_type }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\JatsMetadata")]
pub struct JatsMetadata {
    #[php(prop, name = "copyright")]
    pub copyright: Option<String>,
    #[php(prop, name = "license")]
    pub license: Option<String>,
    pub history_dates: HashMap<String, String>,
    pub contributor_roles: Vec<ContributorRole>,
}

#[php_impl]
impl JatsMetadata {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_history_dates(&self) -> HashMap<String, String> {
        self.history_dates.clone()
    }

    #[php(getter)]
    pub fn get_contributor_roles(&self) -> Vec<ContributorRole> {
        self.contributor_roles.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ContributorRole")]
pub struct ContributorRole {
    #[php(prop, name = "name")]
    pub name: String,
    #[php(prop, name = "role")]
    pub role: Option<String>,
}

#[php_impl]
impl ContributorRole {
    pub fn __construct(name: String, role: Option<String>) -> Self {
        Self { name, role }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EpubMetadata")]
pub struct EpubMetadata {
    #[php(prop, name = "coverage")]
    pub coverage: Option<String>,
    #[php(prop, name = "dc_format")]
    pub dc_format: Option<String>,
    #[php(prop, name = "relation")]
    pub relation: Option<String>,
    #[php(prop, name = "source")]
    pub source: Option<String>,
    #[php(prop, name = "dc_type")]
    pub dc_type: Option<String>,
    #[php(prop, name = "cover_image")]
    pub cover_image: Option<String>,
}

#[php_impl]
impl EpubMetadata {
    pub fn __construct(
        coverage: Option<String>,
        dc_format: Option<String>,
        relation: Option<String>,
        source: Option<String>,
        dc_type: Option<String>,
        cover_image: Option<String>,
    ) -> Self {
        Self {
            coverage,
            dc_format,
            relation,
            source,
            dc_type,
            cover_image,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PstMetadata")]
pub struct PstMetadata {
    #[php(prop, name = "message_count")]
    pub message_count: i64,
}

#[php_impl]
impl PstMetadata {
    pub fn __construct(message_count: Option<i64>) -> Self {
        Self {
            message_count: message_count.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrConfidence")]
pub struct OcrConfidence {
    /// Detection confidence: how confident the OCR engine is that text exists here.
    ///
    /// PaddleOCR provides this as `box_score`, Tesseract doesn't have a direct equivalent.
    /// Range: 0.0 to 1.0 (or None if not available).
    #[php(prop, name = "detection")]
    pub detection: Option<f64>,
    /// Recognition confidence: how confident about the text content.
    ///
    /// Range: 0.0 to 1.0.
    #[php(prop, name = "recognition")]
    pub recognition: f64,
}

#[php_impl]
impl OcrConfidence {
    pub fn __construct(detection: Option<f64>, recognition: Option<f64>) -> Self {
        Self {
            detection,
            recognition: recognition.unwrap_or_default(),
        }
    }

    pub fn from_tesseract(confidence: f64) -> OcrConfidence {
        kreuzberg::OcrConfidence::from_tesseract(confidence).into()
    }

    pub fn from_paddle(box_score: f32, text_score: f32) -> OcrConfidence {
        kreuzberg::OcrConfidence::from_paddle(box_score, text_score).into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrRotation")]
pub struct OcrRotation {
    /// Rotation angle in degrees (0, 90, 180, 270 for PaddleOCR).
    #[php(prop, name = "angle_degrees")]
    pub angle_degrees: f64,
    /// Confidence score for the rotation detection.
    #[php(prop, name = "confidence")]
    pub confidence: Option<f64>,
}

#[php_impl]
impl OcrRotation {
    pub fn __construct(angle_degrees: f64, confidence: Option<f64>) -> Self {
        Self {
            angle_degrees,
            confidence,
        }
    }

    pub fn from_paddle(angle_index: i32, angle_score: f32) -> PhpResult<OcrRotation> {
        kreuzberg::OcrRotation::from_paddle(angle_index, angle_score)
            .map(|val| val.into())
            .map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrElement")]
pub struct OcrElement {
    /// The recognized text content.
    #[php(prop, name = "text")]
    pub text: String,
    /// Bounding geometry (rectangle or quadrilateral).
    #[php(prop, name = "geometry")]
    pub geometry: String,
    /// Confidence scores for detection and recognition.
    pub confidence: OcrConfidence,
    /// Hierarchical level (word, line, block, page).
    #[php(prop, name = "level")]
    pub level: String,
    /// Rotation information (if detected).
    pub rotation: Option<OcrRotation>,
    /// Page number (1-indexed).
    #[php(prop, name = "page_number")]
    pub page_number: i64,
    /// Parent element ID for hierarchical relationships.
    ///
    /// Only used for Tesseract output which has word -> line -> block hierarchy.
    #[php(prop, name = "parent_id")]
    pub parent_id: Option<String>,
    /// Backend-specific metadata that doesn't fit the unified schema.
    pub backend_metadata: HashMap<String, String>,
}

#[php_impl]
impl OcrElement {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_confidence(&self) -> OcrConfidence {
        self.confidence.clone()
    }

    #[php(getter)]
    pub fn get_rotation(&self) -> Option<OcrRotation> {
        self.rotation.clone()
    }

    #[php(getter)]
    pub fn get_backend_metadata(&self) -> HashMap<String, String> {
        self.backend_metadata.clone()
    }

    pub fn with_level(&self, level: String) -> OcrElement {
        panic!("alef: with_level not auto-delegatable")
    }

    pub fn with_rotation(&self, rotation: &OcrRotation) -> OcrElement {
        panic!("alef: with_rotation not auto-delegatable")
    }

    pub fn with_page_number(&self, page_number: i64) -> OcrElement {
        let core_self = kreuzberg::OcrElement {
            text: self.text.clone(),
            geometry: match self.geometry.as_str() {
                "Rectangle" => kreuzberg::OcrBoundingGeometry::Rectangle {
                    left: Default::default(),
                    top: Default::default(),
                    width: Default::default(),
                    height: Default::default(),
                },
                "Quadrilateral" => kreuzberg::OcrBoundingGeometry::Quadrilateral {
                    points: Default::default(),
                },
                _ => kreuzberg::OcrBoundingGeometry::Rectangle {
                    left: Default::default(),
                    top: Default::default(),
                    width: Default::default(),
                    height: Default::default(),
                },
            },
            confidence: self.confidence.clone().into(),
            level: match self.level.as_str() {
                "Word" => kreuzberg::OcrElementLevel::Word,
                "Line" => kreuzberg::OcrElementLevel::Line,
                "Block" => kreuzberg::OcrElementLevel::Block,
                "Page" => kreuzberg::OcrElementLevel::Page,
                _ => kreuzberg::OcrElementLevel::Word,
            },
            rotation: self.rotation.clone().map(Into::into),
            page_number: self.page_number as usize,
            parent_id: self.parent_id.clone(),
            backend_metadata: Default::default(),
        };
        core_self.with_page_number(page_number as usize).into()
    }

    pub fn with_parent_id(&self, parent_id: String) -> OcrElement {
        let core_self = kreuzberg::OcrElement {
            text: self.text.clone(),
            geometry: match self.geometry.as_str() {
                "Rectangle" => kreuzberg::OcrBoundingGeometry::Rectangle {
                    left: Default::default(),
                    top: Default::default(),
                    width: Default::default(),
                    height: Default::default(),
                },
                "Quadrilateral" => kreuzberg::OcrBoundingGeometry::Quadrilateral {
                    points: Default::default(),
                },
                _ => kreuzberg::OcrBoundingGeometry::Rectangle {
                    left: Default::default(),
                    top: Default::default(),
                    width: Default::default(),
                    height: Default::default(),
                },
            },
            confidence: self.confidence.clone().into(),
            level: match self.level.as_str() {
                "Word" => kreuzberg::OcrElementLevel::Word,
                "Line" => kreuzberg::OcrElementLevel::Line,
                "Block" => kreuzberg::OcrElementLevel::Block,
                "Page" => kreuzberg::OcrElementLevel::Page,
                _ => kreuzberg::OcrElementLevel::Word,
            },
            rotation: self.rotation.clone().map(Into::into),
            page_number: self.page_number as usize,
            parent_id: self.parent_id.clone(),
            backend_metadata: Default::default(),
        };
        core_self.with_parent_id(parent_id).into()
    }

    pub fn with_metadata(&self, key: String, value: String) -> OcrElement {
        panic!("alef: with_metadata not auto-delegatable")
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrElementConfig")]
pub struct OcrElementConfig {
    /// Whether to include OCR elements in the extraction result.
    ///
    /// When true, the `ocr_elements` field in `ExtractionResult` will be populated.
    #[php(prop, name = "include_elements")]
    pub include_elements: bool,
    /// Minimum hierarchical level to include.
    ///
    /// Elements below this level (e.g., words when min_level is Line) will be excluded.
    #[php(prop, name = "min_level")]
    pub min_level: String,
    /// Minimum recognition confidence threshold (0.0-1.0).
    ///
    /// Elements with confidence below this threshold will be filtered out.
    #[php(prop, name = "min_confidence")]
    pub min_confidence: f64,
    /// Whether to build hierarchical relationships between elements.
    ///
    /// When true, `parent_id` fields will be populated based on spatial containment.
    /// Only meaningful for Tesseract output.
    #[php(prop, name = "build_hierarchy")]
    pub build_hierarchy: bool,
}

#[php_impl]
impl OcrElementConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageStructure")]
pub struct PageStructure {
    /// Total number of pages/slides/sheets
    #[php(prop, name = "total_count")]
    pub total_count: i64,
    /// Type of paginated unit
    #[php(prop, name = "unit_type")]
    pub unit_type: String,
    /// Character offset boundaries for each page
    ///
    /// Maps character ranges in the extracted content to page numbers.
    /// Used for chunk page range calculation.
    pub boundaries: Option<Vec<PageBoundary>>,
    /// Detailed per-page metadata (optional, only when needed)
    pub pages: Option<Vec<PageInfo>>,
}

#[php_impl]
impl PageStructure {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_boundaries(&self) -> Option<Vec<PageBoundary>> {
        self.boundaries.clone()
    }

    #[php(getter)]
    pub fn get_pages(&self) -> Option<Vec<PageInfo>> {
        self.pages.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageBoundary")]
pub struct PageBoundary {
    /// Byte offset where this page starts in the content string (UTF-8 valid boundary, inclusive)
    #[php(prop, name = "byte_start")]
    pub byte_start: i64,
    /// Byte offset where this page ends in the content string (UTF-8 valid boundary, exclusive)
    #[php(prop, name = "byte_end")]
    pub byte_end: i64,
    /// Page number (1-indexed)
    #[php(prop, name = "page_number")]
    pub page_number: i64,
}

#[php_impl]
impl PageBoundary {
    pub fn __construct(byte_start: i64, byte_end: i64, page_number: i64) -> Self {
        Self {
            byte_start,
            byte_end,
            page_number,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageInfo")]
pub struct PageInfo {
    /// Page number (1-indexed)
    #[php(prop, name = "number")]
    pub number: i64,
    /// Page title (usually for presentations)
    #[php(prop, name = "title")]
    pub title: Option<String>,
    /// Dimensions in points (PDF) or pixels (images): (width, height)
    #[php(prop, name = "dimensions")]
    pub dimensions: Option<String>,
    /// Number of images on this page
    #[php(prop, name = "image_count")]
    pub image_count: Option<i64>,
    /// Number of tables on this page
    #[php(prop, name = "table_count")]
    pub table_count: Option<i64>,
    /// Whether this page is hidden (e.g., in presentations)
    #[php(prop, name = "hidden")]
    pub hidden: Option<bool>,
    /// Whether this page is blank (no meaningful text, no images, no tables)
    ///
    /// A page is considered blank if it has fewer than 3 non-whitespace characters
    /// and contains no tables or images. This is useful for filtering out empty pages
    /// in scanned documents or PDFs with blank separator pages.
    #[php(prop, name = "is_blank")]
    pub is_blank: Option<bool>,
}

#[php_impl]
impl PageInfo {
    pub fn __construct(
        number: i64,
        title: Option<String>,
        dimensions: Option<String>,
        image_count: Option<i64>,
        table_count: Option<i64>,
        hidden: Option<bool>,
        is_blank: Option<bool>,
    ) -> Self {
        Self {
            number,
            title,
            dimensions,
            image_count,
            table_count,
            hidden,
            is_blank,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageContent")]
pub struct PageContent {
    /// Page number (1-indexed)
    #[php(prop, name = "page_number")]
    pub page_number: i64,
    /// Text content for this page
    #[php(prop, name = "content")]
    pub content: String,
    /// Tables found on this page (uses Arc for memory efficiency)
    ///
    /// Serializes as Vec<Table> for JSON compatibility while maintaining
    /// Arc semantics in-memory for zero-copy sharing.
    #[php(prop, name = "tables")]
    pub tables: Vec<String>,
    /// Images found on this page (uses Arc for memory efficiency)
    ///
    /// Serializes as Vec<ExtractedImage> for JSON compatibility while maintaining
    /// Arc semantics in-memory for zero-copy sharing.
    pub images: Vec<ExtractedImage>,
    /// Hierarchy information for the page (when hierarchy extraction is enabled)
    ///
    /// Contains text hierarchy levels (H1-H6) extracted from the page content.
    pub hierarchy: Option<PageHierarchy>,
    /// Whether this page is blank (no meaningful text content)
    ///
    /// Determined during extraction based on text content analysis.
    /// A page is blank if it has fewer than 3 non-whitespace characters
    /// and contains no tables or images.
    #[php(prop, name = "is_blank")]
    pub is_blank: Option<bool>,
    /// Layout detection regions for this page (when layout detection is enabled).
    ///
    /// Contains detected layout regions with class, confidence, bounding box,
    /// and area fraction. Only populated when layout detection is configured.
    pub layout_regions: Option<Vec<LayoutRegion>>,
}

#[php_impl]
impl PageContent {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_images(&self) -> Vec<ExtractedImage> {
        self.images.clone()
    }

    #[php(getter)]
    pub fn get_hierarchy(&self) -> Option<PageHierarchy> {
        self.hierarchy.clone()
    }

    #[php(getter)]
    pub fn get_layout_regions(&self) -> Option<Vec<LayoutRegion>> {
        self.layout_regions.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\LayoutRegion")]
pub struct LayoutRegion {
    /// Layout class name (e.g. "picture", "table", "text", "section_header").
    #[php(prop, name = "class")]
    pub class: String,
    /// Confidence score from the layout detection model (0.0 to 1.0).
    #[php(prop, name = "confidence")]
    pub confidence: f64,
    /// Bounding box in document coordinate space.
    #[php(prop, name = "bounding_box")]
    pub bounding_box: String,
    /// Fraction of the page area covered by this region (0.0 to 1.0).
    #[php(prop, name = "area_fraction")]
    pub area_fraction: f64,
}

#[php_impl]
impl LayoutRegion {
    pub fn __construct(
        class: Option<String>,
        confidence: Option<f64>,
        bounding_box: Option<String>,
        area_fraction: Option<f64>,
    ) -> Self {
        Self {
            class: class.unwrap_or_default(),
            confidence: confidence.unwrap_or_default(),
            bounding_box: bounding_box.unwrap_or_default(),
            area_fraction: area_fraction.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageHierarchy")]
pub struct PageHierarchy {
    /// Number of hierarchy blocks on this page
    #[php(prop, name = "block_count")]
    pub block_count: i64,
    /// Hierarchical blocks with heading levels
    pub blocks: Vec<HierarchicalBlock>,
}

#[php_impl]
impl PageHierarchy {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_blocks(&self) -> Vec<HierarchicalBlock> {
        self.blocks.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HierarchicalBlock")]
pub struct HierarchicalBlock {
    /// The text content of this block
    #[php(prop, name = "text")]
    pub text: String,
    /// The font size of the text in this block
    #[php(prop, name = "font_size")]
    pub font_size: f32,
    /// The hierarchy level of this block (H1-H6 or Body)
    ///
    /// Levels correspond to HTML heading tags:
    /// - "h1": Top-level heading
    /// - "h2": Secondary heading
    /// - "h3": Tertiary heading
    /// - "h4": Quaternary heading
    /// - "h5": Quinary heading
    /// - "h6": Senary heading
    /// - "body": Body text (no heading level)
    #[php(prop, name = "level")]
    pub level: String,
    /// Bounding box information for the block
    ///
    /// Contains coordinates as (left, top, right, bottom) in PDF units.
    #[php(prop, name = "bbox")]
    pub bbox: Option<String>,
}

#[php_impl]
impl HierarchicalBlock {
    pub fn __construct(text: String, font_size: f32, level: String, bbox: Option<String>) -> Self {
        Self {
            text,
            font_size,
            level,
            bbox,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Uri")]
pub struct Uri {
    /// The URL or path string.
    #[php(prop, name = "url")]
    pub url: String,
    /// Optional display text / label for the link.
    #[php(prop, name = "label")]
    pub label: Option<String>,
    /// Optional page number where the URI was found (1-indexed).
    #[php(prop, name = "page")]
    pub page: Option<u32>,
    /// Semantic classification of the URI.
    #[php(prop, name = "kind")]
    pub kind: String,
}

#[php_impl]
impl Uri {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    pub fn with_page(&self, page: u32) -> Uri {
        let core_self = kreuzberg::Uri {
            url: self.url.clone(),
            label: self.label.clone(),
            page: self.page,
            kind: match self.kind.as_str() {
                "Hyperlink" => kreuzberg::UriKind::Hyperlink,
                "Image" => kreuzberg::UriKind::Image,
                "Anchor" => kreuzberg::UriKind::Anchor,
                "Citation" => kreuzberg::UriKind::Citation,
                "Reference" => kreuzberg::UriKind::Reference,
                "Email" => kreuzberg::UriKind::Email,
                _ => kreuzberg::UriKind::Hyperlink,
            },
        };
        core_self.with_page(page).into()
    }

    pub fn hyperlink(url: String, label: Option<String>) -> Uri {
        kreuzberg::Uri::hyperlink(url, label).into()
    }

    pub fn image(url: String, label: Option<String>) -> Uri {
        kreuzberg::Uri::image(url, label).into()
    }

    pub fn citation(url: String, label: Option<String>) -> Uri {
        kreuzberg::Uri::citation(url, label).into()
    }

    pub fn anchor(url: String, label: Option<String>) -> Uri {
        kreuzberg::Uri::anchor(url, label).into()
    }

    pub fn email(url: String, label: Option<String>) -> Uri {
        kreuzberg::Uri::email(url, label).into()
    }

    pub fn reference(url: String, label: Option<String>) -> Uri {
        kreuzberg::Uri::reference(url, label).into()
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\StringBufferPool")]
pub struct StringBufferPool {
    inner: Arc<kreuzberg::utils::StringBufferPool>,
}

#[php_impl]
impl StringBufferPool {}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\ByteBufferPool")]
pub struct ByteBufferPool {
    inner: Arc<kreuzberg::utils::ByteBufferPool>,
}

#[php_impl]
impl ByteBufferPool {}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\TracingLayer")]
pub struct TracingLayer {
    inner: Arc<kreuzberg::service::layers::tracing::TracingLayer>,
}

#[php_impl]
impl TracingLayer {
    pub fn layer(&self, inner: String) -> String {
        self.inner.layer(inner)
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\ApiDoc")]
pub struct ApiDoc {
    inner: Arc<kreuzberg::api::openapi::ApiDoc>,
}

#[php_impl]
impl ApiDoc {}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HealthResponse")]
pub struct HealthResponse {
    /// Health status
    #[php(prop, name = "status")]
    pub status: String,
    /// API version
    #[php(prop, name = "version")]
    pub version: String,
    /// Plugin status (optional)
    #[php(prop, name = "plugins")]
    pub plugins: Option<String>,
}

#[php_impl]
impl HealthResponse {
    pub fn __construct(status: String, version: String, plugins: Option<String>) -> Self {
        Self {
            status,
            version,
            plugins,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\InfoResponse")]
pub struct InfoResponse {
    /// API version
    #[php(prop, name = "version")]
    pub version: String,
    /// Whether using Rust backend
    #[php(prop, name = "rust_backend")]
    pub rust_backend: bool,
}

#[php_impl]
impl InfoResponse {
    pub fn __construct(version: String, rust_backend: bool) -> Self {
        Self { version, rust_backend }
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractResponse")]
pub struct ExtractResponse {
    inner: Arc<kreuzberg::api::ExtractResponse>,
}

#[php_impl]
impl ExtractResponse {}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ApiState")]
pub struct ApiState {
    /// Default extraction configuration
    pub default_config: ExtractionConfig,
    /// Tower service for extraction requests.
    ///
    /// Wrapped in `Arc<Mutex>` because `BoxCloneService` is `Send` but not `Sync`,
    /// while `ApiState` must be `Clone + Sync` for Axum's state requirement.
    /// The lock is held only long enough to clone the service.
    #[php(prop, name = "extraction_service")]
    pub extraction_service: String,
}

#[php_impl]
impl ApiState {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_default_config(&self) -> ExtractionConfig {
        self.default_config.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\CacheStatsResponse")]
pub struct CacheStatsResponse {
    /// Cache directory path
    #[php(prop, name = "directory")]
    pub directory: String,
    /// Total number of cache files
    #[php(prop, name = "total_files")]
    pub total_files: i64,
    /// Total cache size in MB
    #[php(prop, name = "total_size_mb")]
    pub total_size_mb: f64,
    /// Available disk space in MB
    #[php(prop, name = "available_space_mb")]
    pub available_space_mb: f64,
    /// Age of oldest file in days
    #[php(prop, name = "oldest_file_age_days")]
    pub oldest_file_age_days: f64,
    /// Age of newest file in days
    #[php(prop, name = "newest_file_age_days")]
    pub newest_file_age_days: f64,
}

#[php_impl]
impl CacheStatsResponse {
    pub fn __construct(
        directory: String,
        total_files: i64,
        total_size_mb: f64,
        available_space_mb: f64,
        oldest_file_age_days: f64,
        newest_file_age_days: f64,
    ) -> Self {
        Self {
            directory,
            total_files,
            total_size_mb,
            available_space_mb,
            oldest_file_age_days,
            newest_file_age_days,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\CacheClearResponse")]
pub struct CacheClearResponse {
    /// Cache directory path
    #[php(prop, name = "directory")]
    pub directory: String,
    /// Number of files removed
    #[php(prop, name = "removed_files")]
    pub removed_files: i64,
    /// Space freed in MB
    #[php(prop, name = "freed_mb")]
    pub freed_mb: f64,
}

#[php_impl]
impl CacheClearResponse {
    pub fn __construct(directory: String, removed_files: i64, freed_mb: f64) -> Self {
        Self {
            directory,
            removed_files,
            freed_mb,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmbedRequest")]
pub struct EmbedRequest {
    /// Text strings to generate embeddings for (at least one non-empty string required)
    #[php(prop, name = "texts")]
    pub texts: Vec<String>,
    /// Optional embedding configuration (model, batch size, etc.)
    pub config: Option<EmbeddingConfig>,
}

#[php_impl]
impl EmbedRequest {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_config(&self) -> Option<EmbeddingConfig> {
        self.config.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmbedResponse")]
pub struct EmbedResponse {
    /// Generated embeddings (one per input text)
    pub embeddings: Vec<Vec<f32>>,
    /// Model used for embedding generation
    #[php(prop, name = "model")]
    pub model: String,
    /// Dimensionality of the embeddings
    #[php(prop, name = "dimensions")]
    pub dimensions: i64,
    /// Number of embeddings generated
    #[php(prop, name = "count")]
    pub count: i64,
}

#[php_impl]
impl EmbedResponse {
    pub fn __construct(embeddings: Vec<Vec<f32>>, model: String, dimensions: i64, count: i64) -> Self {
        Self {
            embeddings,
            model,
            dimensions,
            count,
        }
    }

    #[php(getter)]
    pub fn get_embeddings(&self) -> Vec<Vec<f32>> {
        self.embeddings.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ChunkRequest")]
pub struct ChunkRequest {
    /// Text to chunk (must not be empty)
    #[php(prop, name = "text")]
    pub text: String,
    /// Optional chunking configuration
    #[php(prop, name = "config")]
    pub config: Option<String>,
    /// Chunker type (text, markdown, yaml, or semantic)
    #[php(prop, name = "chunker_type")]
    pub chunker_type: String,
}

#[php_impl]
impl ChunkRequest {
    pub fn __construct(text: String, chunker_type: String, config: Option<String>) -> Self {
        Self {
            text,
            config,
            chunker_type,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ChunkResponse")]
pub struct ChunkResponse {
    /// List of chunks
    #[php(prop, name = "chunks")]
    pub chunks: Vec<String>,
    /// Total number of chunks
    #[php(prop, name = "chunk_count")]
    pub chunk_count: i64,
    /// Configuration used for chunking
    #[php(prop, name = "config")]
    pub config: String,
    /// Input text size in bytes
    #[php(prop, name = "input_size_bytes")]
    pub input_size_bytes: i64,
    /// Chunker type used for chunking
    #[php(prop, name = "chunker_type")]
    pub chunker_type: String,
}

#[php_impl]
impl ChunkResponse {
    pub fn __construct(
        chunks: Vec<String>,
        chunk_count: i64,
        config: String,
        input_size_bytes: i64,
        chunker_type: String,
    ) -> Self {
        Self {
            chunks,
            chunk_count,
            config,
            input_size_bytes,
            chunker_type,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\VersionResponse")]
pub struct VersionResponse {
    /// Kreuzberg version string
    #[php(prop, name = "version")]
    pub version: String,
}

#[php_impl]
impl VersionResponse {
    pub fn __construct(version: String) -> Self {
        Self { version }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DetectResponse")]
pub struct DetectResponse {
    /// Detected MIME type
    #[php(prop, name = "mime_type")]
    pub mime_type: String,
    /// Original filename (if provided)
    #[php(prop, name = "filename")]
    pub filename: Option<String>,
}

#[php_impl]
impl DetectResponse {
    pub fn __construct(mime_type: String, filename: Option<String>) -> Self {
        Self { mime_type, filename }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ManifestEntryResponse")]
pub struct ManifestEntryResponse {
    /// Relative path within the cache directory
    #[php(prop, name = "relative_path")]
    pub relative_path: String,
    /// SHA256 checksum of the model file
    #[php(prop, name = "sha256")]
    pub sha256: String,
    /// Expected file size in bytes
    #[php(prop, name = "size_bytes")]
    pub size_bytes: i64,
    /// HuggingFace source URL for downloading
    #[php(prop, name = "source_url")]
    pub source_url: String,
}

#[php_impl]
impl ManifestEntryResponse {
    pub fn __construct(relative_path: String, sha256: String, size_bytes: i64, source_url: String) -> Self {
        Self {
            relative_path,
            sha256,
            size_bytes,
            source_url,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ManifestResponse")]
pub struct ManifestResponse {
    /// Kreuzberg version
    #[php(prop, name = "kreuzberg_version")]
    pub kreuzberg_version: String,
    /// Total size of all models in bytes
    #[php(prop, name = "total_size_bytes")]
    pub total_size_bytes: i64,
    /// Number of models in the manifest
    #[php(prop, name = "model_count")]
    pub model_count: i64,
    /// Individual model entries
    pub models: Vec<ManifestEntryResponse>,
}

#[php_impl]
impl ManifestResponse {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_models(&self) -> Vec<ManifestEntryResponse> {
        self.models.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\WarmRequest")]
pub struct WarmRequest {
    /// Download all embedding model presets
    #[php(prop, name = "all_embeddings")]
    pub all_embeddings: bool,
    /// Specific embedding model preset to download
    #[php(prop, name = "embedding_model")]
    pub embedding_model: Option<String>,
}

#[php_impl]
impl WarmRequest {
    pub fn __construct(all_embeddings: Option<bool>, embedding_model: Option<String>) -> Self {
        Self {
            all_embeddings: all_embeddings.unwrap_or_default(),
            embedding_model,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\WarmResponse")]
pub struct WarmResponse {
    /// Cache directory used
    #[php(prop, name = "cache_dir")]
    pub cache_dir: String,
    /// Models that were downloaded
    #[php(prop, name = "downloaded")]
    pub downloaded: Vec<String>,
    /// Models that were already cached
    #[php(prop, name = "already_cached")]
    pub already_cached: Vec<String>,
}

#[php_impl]
impl WarmResponse {
    pub fn __construct(cache_dir: String, downloaded: Vec<String>, already_cached: Vec<String>) -> Self {
        Self {
            cache_dir,
            downloaded,
            already_cached,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\StructuredExtractionResponse")]
pub struct StructuredExtractionResponse {
    /// Structured data conforming to the provided JSON schema
    pub structured_output: String,
    /// Extracted document text content
    #[php(prop, name = "content")]
    pub content: String,
    /// Detected MIME type of the input file
    #[php(prop, name = "mime_type")]
    pub mime_type: String,
}

#[php_impl]
impl StructuredExtractionResponse {
    pub fn __construct(structured_output: String, content: String, mime_type: String) -> Self {
        Self {
            structured_output,
            content,
            mime_type,
        }
    }

    #[php(getter)]
    pub fn get_structured_output(&self) -> String {
        self.structured_output.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OpenWebDocumentResponse")]
pub struct OpenWebDocumentResponse {
    /// Extracted text content
    #[php(prop, name = "page_content")]
    pub page_content: String,
    /// Document metadata
    #[php(prop, name = "metadata")]
    pub metadata: String,
}

#[php_impl]
impl OpenWebDocumentResponse {
    pub fn __construct(page_content: String, metadata: String) -> Self {
        Self { page_content, metadata }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DoclingCompatResponse")]
pub struct DoclingCompatResponse {
    /// Converted document content
    #[php(prop, name = "document")]
    pub document: String,
    /// Processing status
    #[php(prop, name = "status")]
    pub status: String,
}

#[php_impl]
impl DoclingCompatResponse {
    pub fn __construct(document: String, status: String) -> Self {
        Self { document, status }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractFileParams")]
pub struct ExtractFileParams {
    /// Path to the file to extract
    #[php(prop, name = "path")]
    pub path: String,
    /// Optional MIME type hint (auto-detected if not provided)
    #[php(prop, name = "mime_type")]
    pub mime_type: Option<String>,
    /// Extraction configuration (JSON object)
    pub config: Option<String>,
    /// Password for encrypted PDFs
    #[php(prop, name = "pdf_password")]
    pub pdf_password: Option<String>,
    /// Wire format for the response: "json" (default) or "toon"
    #[php(prop, name = "response_format")]
    pub response_format: Option<String>,
}

#[php_impl]
impl ExtractFileParams {
    pub fn __construct(
        path: String,
        mime_type: Option<String>,
        config: Option<String>,
        pdf_password: Option<String>,
        response_format: Option<String>,
    ) -> Self {
        Self {
            path,
            mime_type,
            config,
            pdf_password,
            response_format,
        }
    }

    #[php(getter)]
    pub fn get_config(&self) -> Option<String> {
        self.config.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractBytesParams")]
pub struct ExtractBytesParams {
    /// Base64-encoded file content
    #[php(prop, name = "data")]
    pub data: String,
    /// Optional MIME type hint (auto-detected if not provided)
    #[php(prop, name = "mime_type")]
    pub mime_type: Option<String>,
    /// Extraction configuration (JSON object)
    pub config: Option<String>,
    /// Password for encrypted PDFs
    #[php(prop, name = "pdf_password")]
    pub pdf_password: Option<String>,
    /// Wire format for the response: "json" (default) or "toon"
    #[php(prop, name = "response_format")]
    pub response_format: Option<String>,
}

#[php_impl]
impl ExtractBytesParams {
    pub fn __construct(
        data: String,
        mime_type: Option<String>,
        config: Option<String>,
        pdf_password: Option<String>,
        response_format: Option<String>,
    ) -> Self {
        Self {
            data,
            mime_type,
            config,
            pdf_password,
            response_format,
        }
    }

    #[php(getter)]
    pub fn get_config(&self) -> Option<String> {
        self.config.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\BatchExtractFilesParams")]
pub struct BatchExtractFilesParams {
    /// Paths to files to extract
    #[php(prop, name = "paths")]
    pub paths: Vec<String>,
    /// Extraction configuration (JSON object)
    pub config: Option<String>,
    /// Password for encrypted PDFs
    #[php(prop, name = "pdf_password")]
    pub pdf_password: Option<String>,
    /// Per-file extraction configuration overrides (parallel array to paths).
    /// Each entry is either null (use default) or a FileExtractionConfig JSON object.
    pub file_configs: Option<Vec<Option<String>>>,
    /// Wire format for the response: "json" (default) or "toon"
    #[php(prop, name = "response_format")]
    pub response_format: Option<String>,
}

#[php_impl]
impl BatchExtractFilesParams {
    pub fn __construct(
        paths: Vec<String>,
        config: Option<String>,
        pdf_password: Option<String>,
        file_configs: Option<Vec<Option<String>>>,
        response_format: Option<String>,
    ) -> Self {
        Self {
            paths,
            config,
            pdf_password,
            file_configs,
            response_format,
        }
    }

    #[php(getter)]
    pub fn get_config(&self) -> Option<String> {
        self.config.clone()
    }

    #[php(getter)]
    pub fn get_file_configs(&self) -> Option<Vec<Option<String>>> {
        self.file_configs.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DetectMimeTypeParams")]
pub struct DetectMimeTypeParams {
    /// Path to the file
    #[php(prop, name = "path")]
    pub path: String,
    /// Use content-based detection (default: true)
    #[php(prop, name = "use_content")]
    pub use_content: bool,
}

#[php_impl]
impl DetectMimeTypeParams {
    pub fn __construct(path: String, use_content: bool) -> Self {
        Self { path, use_content }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\CacheWarmParams")]
pub struct CacheWarmParams {
    /// Download all embedding model presets
    #[php(prop, name = "all_embeddings")]
    pub all_embeddings: bool,
    /// Specific embedding preset name to download (e.g. "balanced", "speed", "quality")
    #[php(prop, name = "embedding_model")]
    pub embedding_model: Option<String>,
}

#[php_impl]
impl CacheWarmParams {
    pub fn __construct(all_embeddings: bool, embedding_model: Option<String>) -> Self {
        Self {
            all_embeddings,
            embedding_model,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmbedTextParams")]
pub struct EmbedTextParams {
    /// List of text strings to generate embeddings for
    #[php(prop, name = "texts")]
    pub texts: Vec<String>,
    /// Embedding preset name (default: "balanced"). Available: "speed", "balanced", "quality"
    #[php(prop, name = "preset")]
    pub preset: Option<String>,
    /// LLM model for provider-hosted embeddings (e.g., "openai/text-embedding-3-small").
    /// When set, overrides preset and uses liter-llm for embedding generation.
    #[php(prop, name = "model")]
    pub model: Option<String>,
    /// API key for the LLM provider (optional, falls back to env).
    #[php(prop, name = "api_key")]
    pub api_key: Option<String>,
}

#[php_impl]
impl EmbedTextParams {
    pub fn __construct(
        texts: Vec<String>,
        preset: Option<String>,
        model: Option<String>,
        api_key: Option<String>,
    ) -> Self {
        Self {
            texts,
            preset,
            model,
            api_key,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ExtractStructuredParams")]
pub struct ExtractStructuredParams {
    /// File path to extract from
    #[php(prop, name = "path")]
    pub path: String,
    /// JSON schema for structured output
    pub schema: String,
    /// LLM model (e.g., "openai/gpt-4o")
    #[php(prop, name = "model")]
    pub model: String,
    /// Schema name (default: "extraction")
    #[php(prop, name = "schema_name")]
    pub schema_name: String,
    /// Schema description for the LLM
    #[php(prop, name = "schema_description")]
    pub schema_description: Option<String>,
    /// Custom Jinja2 prompt template
    #[php(prop, name = "prompt")]
    pub prompt: Option<String>,
    /// API key (optional, falls back to env)
    #[php(prop, name = "api_key")]
    pub api_key: Option<String>,
    /// Enable strict mode
    #[php(prop, name = "strict")]
    pub strict: bool,
}

#[php_impl]
impl ExtractStructuredParams {
    pub fn __construct(
        path: String,
        schema: String,
        model: String,
        schema_name: String,
        strict: bool,
        schema_description: Option<String>,
        prompt: Option<String>,
        api_key: Option<String>,
    ) -> Self {
        Self {
            path,
            schema,
            model,
            schema_name,
            schema_description,
            prompt,
            api_key,
            strict,
        }
    }

    #[php(getter)]
    pub fn get_schema(&self) -> String {
        self.schema.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ChunkTextParams")]
pub struct ChunkTextParams {
    /// Text content to split into chunks
    #[php(prop, name = "text")]
    pub text: String,
    /// Maximum characters per chunk (default: 2000)
    #[php(prop, name = "max_characters")]
    pub max_characters: Option<i64>,
    /// Number of overlapping characters between chunks (default: 100)
    #[php(prop, name = "overlap")]
    pub overlap: Option<i64>,
    /// Chunker type: "text", "markdown", "yaml", or "semantic" (default: "text")
    #[php(prop, name = "chunker_type")]
    pub chunker_type: Option<String>,
    /// Topic threshold for semantic chunking (0.0-1.0, default: 0.75)
    #[php(prop, name = "topic_threshold")]
    pub topic_threshold: Option<f32>,
}

#[php_impl]
impl ChunkTextParams {
    pub fn __construct(
        text: String,
        max_characters: Option<i64>,
        overlap: Option<i64>,
        chunker_type: Option<String>,
        topic_threshold: Option<f32>,
    ) -> Self {
        Self {
            text,
            max_characters,
            overlap,
            chunker_type,
            topic_threshold,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DetectedBoundary")]
pub struct DetectedBoundary {
    /// Byte offset of the start of the line in the original text.
    #[php(prop, name = "byte_offset")]
    pub byte_offset: i64,
    /// Whether this boundary looks like a header/section title.
    #[php(prop, name = "is_header")]
    pub is_header: bool,
}

#[php_impl]
impl DetectedBoundary {
    pub fn __construct(byte_offset: i64, is_header: bool) -> Self {
        Self { byte_offset, is_header }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ChunkingResult")]
pub struct ChunkingResult {
    /// List of text chunks
    pub chunks: Vec<Chunk>,
    /// Total number of chunks generated
    #[php(prop, name = "chunk_count")]
    pub chunk_count: i64,
}

#[php_impl]
impl ChunkingResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_chunks(&self) -> Vec<Chunk> {
        self.chunks.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\MergedChunk")]
pub struct MergedChunk {
    #[php(prop, name = "text")]
    pub text: String,
    #[php(prop, name = "byte_start")]
    pub byte_start: i64,
    #[php(prop, name = "byte_end")]
    pub byte_end: i64,
}

#[php_impl]
impl MergedChunk {
    pub fn __construct(text: String, byte_start: i64, byte_end: i64) -> Self {
        Self {
            text,
            byte_start,
            byte_end,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\YakeParams")]
pub struct YakeParams {
    /// Window size for co-occurrence analysis (default: 2).
    ///
    /// Controls the context window for computing co-occurrence statistics.
    #[php(prop, name = "window_size")]
    pub window_size: i64,
}

#[php_impl]
impl YakeParams {
    pub fn __construct(window_size: Option<i64>) -> Self {
        Self {
            window_size: window_size.unwrap_or(2),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> YakeParams {
        kreuzberg::YakeParams::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\RakeParams")]
pub struct RakeParams {
    /// Minimum word length to consider (default: 1).
    #[php(prop, name = "min_word_length")]
    pub min_word_length: i64,
    /// Maximum words in a keyword phrase (default: 3).
    #[php(prop, name = "max_words_per_phrase")]
    pub max_words_per_phrase: i64,
}

#[php_impl]
impl RakeParams {
    pub fn __construct(min_word_length: Option<i64>, max_words_per_phrase: Option<i64>) -> Self {
        Self {
            min_word_length: min_word_length.unwrap_or(1),
            max_words_per_phrase: max_words_per_phrase.unwrap_or(3),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> RakeParams {
        kreuzberg::RakeParams::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\KeywordConfig")]
#[allow(clippy::similar_names)]
pub struct KeywordConfig {
    /// Algorithm to use for extraction.
    #[php(prop, name = "algorithm")]
    pub algorithm: String,
    /// Maximum number of keywords to extract (default: 10).
    #[php(prop, name = "max_keywords")]
    pub max_keywords: i64,
    /// Minimum score threshold (0.0-1.0, default: 0.0).
    ///
    /// Keywords with scores below this threshold are filtered out.
    /// Note: Score ranges differ between algorithms.
    #[php(prop, name = "min_score")]
    pub min_score: f32,
    /// N-gram range for keyword extraction (min, max).
    ///
    /// (1, 1) = unigrams only
    /// (1, 2) = unigrams and bigrams
    /// (1, 3) = unigrams, bigrams, and trigrams (default)
    #[php(prop, name = "ngram_range")]
    pub ngram_range: String,
    /// Language code for stopword filtering (e.g., "en", "de", "fr").
    ///
    /// If None, no stopword filtering is applied.
    #[php(prop, name = "language")]
    pub language: Option<String>,
    /// YAKE-specific tuning parameters.
    pub yake_params: Option<YakeParams>,
    /// RAKE-specific tuning parameters.
    pub rake_params: Option<RakeParams>,
}

#[php_impl]
impl KeywordConfig {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_yake_params(&self) -> Option<YakeParams> {
        self.yake_params.clone()
    }

    #[php(getter)]
    pub fn get_rake_params(&self) -> Option<RakeParams> {
        self.rake_params.clone()
    }

    pub fn with_max_keywords(&self, max: i64) -> KeywordConfig {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::KeywordConfig {
            algorithm: match self.algorithm.as_str() {
                "Yake" => kreuzberg::KeywordAlgorithm::Yake,
                "Rake" => kreuzberg::KeywordAlgorithm::Rake,
                _ => kreuzberg::KeywordAlgorithm::Yake,
            },
            max_keywords: self.max_keywords as usize,
            min_score: self.min_score,
            ngram_range: Default::default(),
            language: self.language.clone(),
            yake_params: self.yake_params.clone().map(Into::into),
            rake_params: self.rake_params.clone().map(Into::into),
            ..Default::default()
        };
        core_self.with_max_keywords(max as usize).into()
    }

    pub fn with_min_score(&self, score: f32) -> KeywordConfig {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::KeywordConfig {
            algorithm: match self.algorithm.as_str() {
                "Yake" => kreuzberg::KeywordAlgorithm::Yake,
                "Rake" => kreuzberg::KeywordAlgorithm::Rake,
                _ => kreuzberg::KeywordAlgorithm::Yake,
            },
            max_keywords: self.max_keywords as usize,
            min_score: self.min_score,
            ngram_range: Default::default(),
            language: self.language.clone(),
            yake_params: self.yake_params.clone().map(Into::into),
            rake_params: self.rake_params.clone().map(Into::into),
            ..Default::default()
        };
        core_self.with_min_score(score).into()
    }

    pub fn with_ngram_range(&self, min: i64, max: i64) -> KeywordConfig {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::KeywordConfig {
            algorithm: match self.algorithm.as_str() {
                "Yake" => kreuzberg::KeywordAlgorithm::Yake,
                "Rake" => kreuzberg::KeywordAlgorithm::Rake,
                _ => kreuzberg::KeywordAlgorithm::Yake,
            },
            max_keywords: self.max_keywords as usize,
            min_score: self.min_score,
            ngram_range: Default::default(),
            language: self.language.clone(),
            yake_params: self.yake_params.clone().map(Into::into),
            rake_params: self.rake_params.clone().map(Into::into),
            ..Default::default()
        };
        core_self.with_ngram_range(min as usize, max as usize).into()
    }

    pub fn with_language(&self, lang: String) -> KeywordConfig {
        #[allow(clippy::needless_update)]
        let core_self = kreuzberg::KeywordConfig {
            algorithm: match self.algorithm.as_str() {
                "Yake" => kreuzberg::KeywordAlgorithm::Yake,
                "Rake" => kreuzberg::KeywordAlgorithm::Rake,
                _ => kreuzberg::KeywordAlgorithm::Yake,
            },
            max_keywords: self.max_keywords as usize,
            min_score: self.min_score,
            ngram_range: Default::default(),
            language: self.language.clone(),
            yake_params: self.yake_params.clone().map(Into::into),
            rake_params: self.rake_params.clone().map(Into::into),
            ..Default::default()
        };
        core_self.with_language(lang).into()
    }

    pub fn with_yake_params(&self, params: &YakeParams) -> KeywordConfig {
        panic!("alef: with_yake_params not auto-delegatable")
    }

    pub fn with_rake_params(&self, params: &RakeParams) -> KeywordConfig {
        panic!("alef: with_rake_params not auto-delegatable")
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> KeywordConfig {
        kreuzberg::KeywordConfig::default().into()
    }

    pub fn yake() -> KeywordConfig {
        kreuzberg::KeywordConfig::yake().into()
    }

    pub fn rake() -> KeywordConfig {
        kreuzberg::KeywordConfig::rake().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\Keyword")]
pub struct Keyword {
    /// The keyword text.
    #[php(prop, name = "text")]
    pub text: String,
    /// Relevance score (higher is better, algorithm-specific range).
    #[php(prop, name = "score")]
    pub score: f32,
    /// Algorithm that extracted this keyword.
    #[php(prop, name = "algorithm")]
    pub algorithm: String,
    /// Optional positions where keyword appears in text (character offsets).
    #[php(prop, name = "positions")]
    pub positions: Option<Vec<i64>>,
}

#[php_impl]
impl Keyword {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    pub fn with_positions(text: String, score: f32, algorithm: String, positions: Vec<i64>) -> Keyword {
        panic!("alef: with_positions not auto-delegatable")
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OcrCacheStats")]
pub struct OcrCacheStats {
    #[php(prop, name = "total_files")]
    pub total_files: i64,
    #[php(prop, name = "total_size_mb")]
    pub total_size_mb: f64,
}

#[php_impl]
impl OcrCacheStats {
    pub fn __construct(total_files: Option<i64>, total_size_mb: Option<f64>) -> Self {
        Self {
            total_files: total_files.unwrap_or_default(),
            total_size_mb: total_size_mb.unwrap_or_default(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\RecognizedTable")]
pub struct RecognizedTable {
    /// Detection bbox that this table corresponds to (for matching).
    pub detection_bbox: BBox,
    /// Table cells as a 2D vector (rows x columns).
    pub cells: Vec<Vec<String>>,
    /// Rendered markdown table.
    #[php(prop, name = "markdown")]
    pub markdown: String,
}

#[php_impl]
impl RecognizedTable {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_detection_bbox(&self) -> BBox {
        self.detection_bbox.clone()
    }

    #[php(getter)]
    pub fn get_cells(&self) -> Vec<Vec<String>> {
        self.cells.clone()
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\TessdataManager")]
pub struct TessdataManager {
    inner: Arc<kreuzberg::ocr::TessdataManager>,
}

#[php_impl]
impl TessdataManager {
    pub fn cache_dir(&self) -> String {
        self.inner.cache_dir().to_string_lossy().to_string()
    }

    pub fn is_language_cached(&self, lang: String) -> bool {
        self.inner.is_language_cached(&lang)
    }

    pub fn ensure_all_languages(&self) -> PhpResult<i64> {
        let result = self
            .inner
            .ensure_all_languages()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result as i64)
    }

    pub fn manifest() -> Vec<String> {
        Vec::new()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PaddleOcrConfig")]
pub struct PaddleOcrConfig {
    /// Language code (e.g., "en", "ch", "jpn", "kor", "deu", "fra")
    #[php(prop, name = "language")]
    pub language: String,
    /// Optional custom cache directory for model files
    #[php(prop, name = "cache_dir")]
    pub cache_dir: Option<String>,
    /// Enable angle classification for rotated text (default: false).
    /// Can misfire on short text regions, rotating crops incorrectly before recognition.
    #[php(prop, name = "use_angle_cls")]
    pub use_angle_cls: bool,
    /// Enable table structure detection (default: false)
    #[php(prop, name = "enable_table_detection")]
    pub enable_table_detection: bool,
    /// Database threshold for text detection (default: 0.3)
    /// Range: 0.0-1.0, higher values require more confident detections
    #[php(prop, name = "det_db_thresh")]
    pub det_db_thresh: f32,
    /// Box threshold for text bounding box refinement (default: 0.5)
    /// Range: 0.0-1.0
    #[php(prop, name = "det_db_box_thresh")]
    pub det_db_box_thresh: f32,
    /// Unclip ratio for expanding text bounding boxes (default: 1.6)
    /// Controls the expansion of detected text regions
    #[php(prop, name = "det_db_unclip_ratio")]
    pub det_db_unclip_ratio: f32,
    /// Maximum side length for detection image (default: 960)
    /// Larger images may be resized to this limit for faster inference
    #[php(prop, name = "det_limit_side_len")]
    pub det_limit_side_len: u32,
    /// Batch size for recognition inference (default: 6)
    /// Number of text regions to process simultaneously
    #[php(prop, name = "rec_batch_num")]
    pub rec_batch_num: u32,
    /// Padding in pixels added around the image before detection (default: 10).
    /// Large values can include surrounding content like table gridlines.
    #[php(prop, name = "padding")]
    pub padding: u32,
    /// Minimum recognition confidence score for text lines (default: 0.5).
    /// Text regions with recognition confidence below this threshold are discarded.
    /// Matches PaddleOCR Python's `drop_score` parameter.
    /// Range: 0.0-1.0
    #[php(prop, name = "drop_score")]
    pub drop_score: f32,
    /// Model tier controlling detection/recognition model size and accuracy trade-off.
    /// - `"mobile"` (default): Lightweight models (~4.5MB detection, ~16.5MB recognition), fast download and inference
    /// - `"server"`: Large, high-accuracy models (~88MB detection, ~84MB recognition), best for GPU or complex documents
    #[php(prop, name = "model_tier")]
    pub model_tier: String,
}

#[php_impl]
impl PaddleOcrConfig {
    pub fn __construct(
        language: Option<String>,
        cache_dir: Option<String>,
        use_angle_cls: Option<bool>,
        enable_table_detection: Option<bool>,
        det_db_thresh: Option<f32>,
        det_db_box_thresh: Option<f32>,
        det_db_unclip_ratio: Option<f32>,
        det_limit_side_len: Option<u32>,
        rec_batch_num: Option<u32>,
        padding: Option<u32>,
        drop_score: Option<f32>,
        model_tier: Option<String>,
    ) -> Self {
        Self {
            language: language.unwrap_or_default(),
            cache_dir,
            use_angle_cls: use_angle_cls.unwrap_or_default(),
            enable_table_detection: enable_table_detection.unwrap_or_default(),
            det_db_thresh: det_db_thresh.unwrap_or_default(),
            det_db_box_thresh: det_db_box_thresh.unwrap_or_default(),
            det_db_unclip_ratio: det_db_unclip_ratio.unwrap_or_default(),
            det_limit_side_len: det_limit_side_len.unwrap_or_default(),
            rec_batch_num: rec_batch_num.unwrap_or_default(),
            padding: padding.unwrap_or_default(),
            drop_score: drop_score.unwrap_or_default(),
            model_tier: model_tier.unwrap_or_default(),
        }
    }

    pub fn with_cache_dir(&self, path: String) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_cache_dir(std::path::PathBuf::from(path)).into()
    }

    pub fn with_table_detection(&self, enable: bool) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_table_detection(enable).into()
    }

    pub fn with_angle_cls(&self, enable: bool) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_angle_cls(enable).into()
    }

    pub fn with_det_db_thresh(&self, threshold: f32) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_det_db_thresh(threshold).into()
    }

    pub fn with_det_db_box_thresh(&self, threshold: f32) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_det_db_box_thresh(threshold).into()
    }

    pub fn with_det_db_unclip_ratio(&self, ratio: f32) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_det_db_unclip_ratio(ratio).into()
    }

    pub fn with_det_limit_side_len(&self, length: u32) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_det_limit_side_len(length).into()
    }

    pub fn with_rec_batch_num(&self, batch_size: u32) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_rec_batch_num(batch_size).into()
    }

    pub fn with_drop_score(&self, score: f32) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_drop_score(score).into()
    }

    pub fn with_padding(&self, padding: u32) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_padding(padding).into()
    }

    pub fn with_model_tier(&self, tier: String) -> PaddleOcrConfig {
        let core_self = kreuzberg::PaddleOcrConfig {
            language: self.language.clone(),
            cache_dir: self.cache_dir.clone().map(Into::into),
            use_angle_cls: self.use_angle_cls,
            enable_table_detection: self.enable_table_detection,
            det_db_thresh: self.det_db_thresh,
            det_db_box_thresh: self.det_db_box_thresh,
            det_db_unclip_ratio: self.det_db_unclip_ratio,
            det_limit_side_len: self.det_limit_side_len,
            rec_batch_num: self.rec_batch_num,
            padding: self.padding,
            drop_score: self.drop_score,
            model_tier: self.model_tier.clone(),
        };
        core_self.with_model_tier(tier).into()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn default() -> PaddleOcrConfig {
        kreuzberg::PaddleOcrConfig::default().into()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\ModelPaths")]
#[allow(clippy::similar_names)]
pub struct ModelPaths {
    /// Path to the detection model directory.
    #[php(prop, name = "det_model")]
    pub det_model: String,
    /// Path to the classification model directory.
    #[php(prop, name = "cls_model")]
    pub cls_model: String,
    /// Path to the recognition model directory.
    #[php(prop, name = "rec_model")]
    pub rec_model: String,
    /// Path to the character dictionary file.
    #[php(prop, name = "dict_file")]
    pub dict_file: String,
}

#[php_impl]
impl ModelPaths {
    pub fn __construct(det_model: String, cls_model: String, rec_model: String, dict_file: String) -> Self {
        Self {
            det_model,
            cls_model,
            rec_model,
            dict_file,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\OrientationResult")]
pub struct OrientationResult {
    /// Detected orientation in degrees (0, 90, 180, or 270).
    #[php(prop, name = "degrees")]
    pub degrees: u32,
    /// Confidence score (0.0-1.0).
    #[php(prop, name = "confidence")]
    pub confidence: f32,
}

#[php_impl]
impl OrientationResult {
    pub fn __construct(degrees: u32, confidence: f32) -> Self {
        Self { degrees, confidence }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\BBox")]
#[allow(clippy::similar_names)]
pub struct BBox {
    #[php(prop, name = "x1")]
    pub x1: f32,
    #[php(prop, name = "y1")]
    pub y1: f32,
    #[php(prop, name = "x2")]
    pub x2: f32,
    #[php(prop, name = "y2")]
    pub y2: f32,
}

#[php_impl]
impl BBox {
    pub fn __construct(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub fn width(&self) -> f32 {
        let core_self = kreuzberg::BBox {
            x1: self.x1,
            y1: self.y1,
            x2: self.x2,
            y2: self.y2,
        };
        core_self.width()
    }

    pub fn height(&self) -> f32 {
        let core_self = kreuzberg::BBox {
            x1: self.x1,
            y1: self.y1,
            x2: self.x2,
            y2: self.y2,
        };
        core_self.height()
    }

    pub fn area(&self) -> f32 {
        let core_self = kreuzberg::BBox {
            x1: self.x1,
            y1: self.y1,
            x2: self.x2,
            y2: self.y2,
        };
        core_self.area()
    }

    pub fn center(&self) -> String {
        String::from("[unimplemented: center]")
    }

    pub fn intersection_area(&self, other: &BBox) -> f32 {
        0.0f32
    }

    pub fn iou(&self, other: &BBox) -> f32 {
        0.0f32
    }

    pub fn containment_of(&self, other: &BBox) -> f32 {
        0.0f32
    }

    pub fn page_coverage(&self, page_width: f32, page_height: f32) -> f32 {
        let core_self = kreuzberg::BBox {
            x1: self.x1,
            y1: self.y1,
            x2: self.x2,
            y2: self.y2,
        };
        core_self.page_coverage(page_width, page_height)
    }

    pub fn fmt(&self, f: String) -> String {
        String::from("[unimplemented: fmt]")
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\LayoutDetection")]
pub struct LayoutDetection {
    #[php(prop, name = "class")]
    pub class: String,
    #[php(prop, name = "confidence")]
    pub confidence: f32,
    pub bbox: BBox,
}

#[php_impl]
impl LayoutDetection {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_bbox(&self) -> BBox {
        self.bbox.clone()
    }

    pub fn fmt(&self, f: String) -> String {
        String::from("[unimplemented: fmt]")
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\DetectionResult")]
pub struct DetectionResult {
    #[php(prop, name = "page_width")]
    pub page_width: u32,
    #[php(prop, name = "page_height")]
    pub page_height: u32,
    pub detections: Vec<LayoutDetection>,
}

#[php_impl]
impl DetectionResult {
    pub fn from_json(json: String) -> PhpResult<Self> {
        serde_json::from_str(&json).map_err(|e| PhpException::default(e.to_string()))
    }

    #[php(getter)]
    pub fn get_detections(&self) -> Vec<LayoutDetection> {
        self.detections.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\EmbeddedFile")]
pub struct EmbeddedFile {
    /// The filename as stored in the PDF name tree.
    #[php(prop, name = "name")]
    pub name: String,
    /// Raw file bytes from the embedded stream.
    pub data: Vec<u8>,
    /// MIME type if specified in the filespec, otherwise `None`.
    #[php(prop, name = "mime_type")]
    pub mime_type: Option<String>,
}

#[php_impl]
impl EmbeddedFile {
    pub fn __construct(name: String, data: Vec<u8>, mime_type: Option<String>) -> Self {
        Self { name, data, mime_type }
    }

    #[php(getter)]
    pub fn get_data(&self) -> Vec<u8> {
        self.data.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\FontSizeCluster")]
pub struct FontSizeCluster {
    /// The centroid (mean) font size of this cluster
    #[php(prop, name = "centroid")]
    pub centroid: f32,
    /// The text blocks that belong to this cluster
    #[php(prop, name = "members")]
    pub members: Vec<String>,
}

#[php_impl]
impl FontSizeCluster {
    pub fn __construct(centroid: f32, members: Vec<String>) -> Self {
        Self { centroid, members }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\CharData")]
#[allow(clippy::similar_names)]
pub struct CharData {
    /// The character text content
    #[php(prop, name = "text")]
    pub text: String,
    /// X position in PDF units
    #[php(prop, name = "x")]
    pub x: f32,
    /// Y position in PDF units
    #[php(prop, name = "y")]
    pub y: f32,
    /// Font size in points
    #[php(prop, name = "font_size")]
    pub font_size: f32,
    /// Character width in PDF units
    #[php(prop, name = "width")]
    pub width: f32,
    /// Character height in PDF units
    #[php(prop, name = "height")]
    pub height: f32,
    /// Whether the font is bold (from pdfium force-bold flag)
    #[php(prop, name = "is_bold")]
    pub is_bold: bool,
    /// Whether the font is italic
    #[php(prop, name = "is_italic")]
    pub is_italic: bool,
    /// Baseline Y position (from character origin, falls back to bounds bottom)
    #[php(prop, name = "baseline_y")]
    pub baseline_y: f32,
}

#[php_impl]
impl CharData {
    pub fn __construct(
        text: String,
        x: f32,
        y: f32,
        font_size: f32,
        width: f32,
        height: f32,
        is_bold: bool,
        is_italic: bool,
        baseline_y: f32,
    ) -> Self {
        Self {
            text,
            x,
            y,
            font_size,
            width,
            height,
            is_bold,
            is_italic,
            baseline_y,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\HierarchyBlock")]
pub struct HierarchyBlock {
    /// The text content
    #[php(prop, name = "text")]
    pub text: String,
    /// The bounding box of the block
    #[php(prop, name = "bbox")]
    pub bbox: String,
    /// The font size of the text in this block
    #[php(prop, name = "font_size")]
    pub font_size: f32,
    /// The hierarchy level of this block (H1-H6 or Body)
    #[php(prop, name = "hierarchy_level")]
    pub hierarchy_level: String,
}

#[php_impl]
impl HierarchyBlock {
    pub fn __construct(text: String, bbox: String, font_size: f32, hierarchy_level: String) -> Self {
        Self {
            text,
            bbox,
            font_size,
            hierarchy_level,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PdfImage")]
pub struct PdfImage {
    #[php(prop, name = "page_number")]
    pub page_number: i64,
    #[php(prop, name = "image_index")]
    pub image_index: i64,
    #[php(prop, name = "width")]
    pub width: i64,
    #[php(prop, name = "height")]
    pub height: i64,
    #[php(prop, name = "color_space")]
    pub color_space: Option<String>,
    #[php(prop, name = "bits_per_component")]
    pub bits_per_component: Option<i64>,
    /// Original PDF stream filters (e.g. `["FlateDecode"]`, `["DCTDecode"]`).
    #[php(prop, name = "filters")]
    pub filters: Vec<String>,
    /// The decoded image bytes in a standard format (JPEG, PNG, etc.).
    pub data: Vec<u8>,
    /// The format of `data` after decoding: `"jpeg"`, `"png"`, `"jpeg2000"`, `"ccitt"`, or `"raw"`.
    #[php(prop, name = "decoded_format")]
    pub decoded_format: String,
}

#[php_impl]
impl PdfImage {
    pub fn __construct(
        page_number: i64,
        image_index: i64,
        width: i64,
        height: i64,
        filters: Vec<String>,
        data: Vec<u8>,
        decoded_format: String,
        color_space: Option<String>,
        bits_per_component: Option<i64>,
    ) -> Self {
        Self {
            page_number,
            image_index,
            width,
            height,
            color_space,
            bits_per_component,
            filters,
            data,
            decoded_format,
        }
    }

    #[php(getter)]
    pub fn get_data(&self) -> Vec<u8> {
        self.data.clone()
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageLayoutResult")]
pub struct PageLayoutResult {
    #[php(prop, name = "page_index")]
    pub page_index: i64,
    #[php(prop, name = "regions")]
    pub regions: Vec<String>,
    #[php(prop, name = "page_width_pts")]
    pub page_width_pts: f32,
    #[php(prop, name = "page_height_pts")]
    pub page_height_pts: f32,
    /// Width of the rendered image used for layout detection (pixels).
    #[php(prop, name = "render_width_px")]
    pub render_width_px: u32,
    /// Height of the rendered image used for layout detection (pixels).
    #[php(prop, name = "render_height_px")]
    pub render_height_px: u32,
}

#[php_impl]
impl PageLayoutResult {
    pub fn __construct(
        page_index: i64,
        regions: Vec<String>,
        page_width_pts: f32,
        page_height_pts: f32,
        render_width_px: u32,
        render_height_px: u32,
    ) -> Self {
        Self {
            page_index,
            regions,
            page_width_pts,
            page_height_pts,
            render_width_px,
            render_height_px,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\PageTiming")]
pub struct PageTiming {
    /// Time to render the PDF page to a raster image (amortized from batch render).
    #[php(prop, name = "render_ms")]
    pub render_ms: f64,
    /// Time spent in image preprocessing (resize, normalize, tensor construction).
    #[php(prop, name = "preprocess_ms")]
    pub preprocess_ms: f64,
    /// Time for the ONNX model session.run() call (actual neural network inference).
    #[php(prop, name = "onnx_ms")]
    pub onnx_ms: f64,
    /// Total model inference time (preprocess + onnx), as measured by the engine.
    #[php(prop, name = "inference_ms")]
    pub inference_ms: f64,
    /// Time spent in postprocessing (confidence filtering, overlap resolution).
    #[php(prop, name = "postprocess_ms")]
    pub postprocess_ms: f64,
    /// Time to map pixel-space bounding boxes to PDF coordinate space.
    #[php(prop, name = "mapping_ms")]
    pub mapping_ms: f64,
}

#[php_impl]
impl PageTiming {
    pub fn __construct(
        render_ms: f64,
        preprocess_ms: f64,
        onnx_ms: f64,
        inference_ms: f64,
        postprocess_ms: f64,
        mapping_ms: f64,
    ) -> Self {
        Self {
            render_ms,
            preprocess_ms,
            onnx_ms,
            inference_ms,
            postprocess_ms,
            mapping_ms,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[php_class]
#[php(name = "Kreuzberg\\CommonPdfMetadata")]
#[allow(clippy::similar_names)]
pub struct CommonPdfMetadata {
    #[php(prop, name = "title")]
    pub title: Option<String>,
    #[php(prop, name = "subject")]
    pub subject: Option<String>,
    #[php(prop, name = "authors")]
    pub authors: Option<Vec<String>>,
    #[php(prop, name = "keywords")]
    pub keywords: Option<Vec<String>>,
    #[php(prop, name = "created_at")]
    pub created_at: Option<String>,
    #[php(prop, name = "modified_at")]
    pub modified_at: Option<String>,
    #[php(prop, name = "created_by")]
    pub created_by: Option<String>,
}

#[php_impl]
impl CommonPdfMetadata {
    pub fn __construct(
        title: Option<String>,
        subject: Option<String>,
        authors: Option<Vec<String>>,
        keywords: Option<Vec<String>>,
        created_at: Option<String>,
        modified_at: Option<String>,
        created_by: Option<String>,
    ) -> Self {
        Self {
            title,
            subject,
            authors,
            keywords,
            created_at,
            modified_at,
            created_by,
        }
    }
}

#[derive(Clone)]
#[php_class]
#[php(name = "Kreuzberg\\PdfUnifiedExtractionResult")]
pub struct PdfUnifiedExtractionResult {
    inner: Arc<kreuzberg::pdf::text::PdfUnifiedExtractionResult>,
}

#[php_impl]
impl PdfUnifiedExtractionResult {}

// ExecutionProviderType enum values
pub const EXECUTIONPROVIDERTYPE_AUTO: &str = "Auto";
pub const EXECUTIONPROVIDERTYPE_CPU: &str = "Cpu";
pub const EXECUTIONPROVIDERTYPE_COREML: &str = "CoreMl";
pub const EXECUTIONPROVIDERTYPE_CUDA: &str = "Cuda";
pub const EXECUTIONPROVIDERTYPE_TENSORRT: &str = "TensorRt";

// HtmlTheme enum values
pub const HTMLTHEME_DEFAULT: &str = "Default";
pub const HTMLTHEME_GITHUB: &str = "GitHub";
pub const HTMLTHEME_DARK: &str = "Dark";
pub const HTMLTHEME_LIGHT: &str = "Light";
pub const HTMLTHEME_UNSTYLED: &str = "Unstyled";

// TableModel enum values
pub const TABLEMODEL_TATR: &str = "Tatr";
pub const TABLEMODEL_SLANETWIRED: &str = "SlanetWired";
pub const TABLEMODEL_SLANETWIRELESS: &str = "SlanetWireless";
pub const TABLEMODEL_SLANETPLUS: &str = "SlanetPlus";
pub const TABLEMODEL_SLANETAUTO: &str = "SlanetAuto";
pub const TABLEMODEL_DISABLED: &str = "Disabled";

// PdfBackend enum values
pub const PDFBACKEND_PDFIUM: &str = "Pdfium";
pub const PDFBACKEND_PDFOXIDE: &str = "PdfOxide";
pub const PDFBACKEND_AUTO: &str = "Auto";

// ChunkerType enum values
pub const CHUNKERTYPE_TEXT: &str = "Text";
pub const CHUNKERTYPE_MARKDOWN: &str = "Markdown";
pub const CHUNKERTYPE_YAML: &str = "Yaml";
pub const CHUNKERTYPE_SEMANTIC: &str = "Semantic";

// ChunkSizing enum values
pub const CHUNKSIZING_CHARACTERS: &str = "Characters";
pub const CHUNKSIZING_TOKENIZER: &str = "Tokenizer";

// EmbeddingModelType enum values
pub const EMBEDDINGMODELTYPE_PRESET: &str = "Preset";
pub const EMBEDDINGMODELTYPE_CUSTOM: &str = "Custom";
pub const EMBEDDINGMODELTYPE_LLM: &str = "Llm";

// CodeContentMode enum values
pub const CODECONTENTMODE_CHUNKS: &str = "Chunks";
pub const CODECONTENTMODE_RAW: &str = "Raw";
pub const CODECONTENTMODE_STRUCTURE: &str = "Structure";

// FracType enum values
pub const FRACTYPE_BAR: &str = "Bar";
pub const FRACTYPE_NOBAR: &str = "NoBar";
pub const FRACTYPE_LINEAR: &str = "Linear";
pub const FRACTYPE_SKEWED: &str = "Skewed";

// OcrBackendType enum values
pub const OCRBACKENDTYPE_TESSERACT: &str = "Tesseract";
pub const OCRBACKENDTYPE_EASYOCR: &str = "EasyOCR";
pub const OCRBACKENDTYPE_PADDLEOCR: &str = "PaddleOCR";
pub const OCRBACKENDTYPE_CUSTOM: &str = "Custom";

// ReductionLevel enum values
pub const REDUCTIONLEVEL_OFF: &str = "Off";
pub const REDUCTIONLEVEL_LIGHT: &str = "Light";
pub const REDUCTIONLEVEL_MODERATE: &str = "Moderate";
pub const REDUCTIONLEVEL_AGGRESSIVE: &str = "Aggressive";
pub const REDUCTIONLEVEL_MAXIMUM: &str = "Maximum";

// PdfAnnotationType enum values
pub const PDFANNOTATIONTYPE_TEXT: &str = "Text";
pub const PDFANNOTATIONTYPE_HIGHLIGHT: &str = "Highlight";
pub const PDFANNOTATIONTYPE_LINK: &str = "Link";
pub const PDFANNOTATIONTYPE_STAMP: &str = "Stamp";
pub const PDFANNOTATIONTYPE_UNDERLINE: &str = "Underline";
pub const PDFANNOTATIONTYPE_STRIKEOUT: &str = "StrikeOut";
pub const PDFANNOTATIONTYPE_OTHER: &str = "Other";

// BlockType enum values
pub const BLOCKTYPE_PARAGRAPH: &str = "Paragraph";
pub const BLOCKTYPE_HEADING: &str = "Heading";
pub const BLOCKTYPE_BLOCKQUOTE: &str = "Blockquote";
pub const BLOCKTYPE_CODEBLOCK: &str = "CodeBlock";
pub const BLOCKTYPE_LISTITEM: &str = "ListItem";
pub const BLOCKTYPE_ORDEREDLIST: &str = "OrderedList";
pub const BLOCKTYPE_BULLETLIST: &str = "BulletList";
pub const BLOCKTYPE_TASKLIST: &str = "TaskList";
pub const BLOCKTYPE_DEFINITIONLIST: &str = "DefinitionList";
pub const BLOCKTYPE_DEFINITIONTERM: &str = "DefinitionTerm";
pub const BLOCKTYPE_DEFINITIONDESCRIPTION: &str = "DefinitionDescription";
pub const BLOCKTYPE_DIV: &str = "Div";
pub const BLOCKTYPE_SECTION: &str = "Section";
pub const BLOCKTYPE_THEMATICBREAK: &str = "ThematicBreak";
pub const BLOCKTYPE_RAWBLOCK: &str = "RawBlock";
pub const BLOCKTYPE_MATHDISPLAY: &str = "MathDisplay";

// InlineType enum values
pub const INLINETYPE_TEXT: &str = "Text";
pub const INLINETYPE_STRONG: &str = "Strong";
pub const INLINETYPE_EMPHASIS: &str = "Emphasis";
pub const INLINETYPE_HIGHLIGHT: &str = "Highlight";
pub const INLINETYPE_SUBSCRIPT: &str = "Subscript";
pub const INLINETYPE_SUPERSCRIPT: &str = "Superscript";
pub const INLINETYPE_INSERT: &str = "Insert";
pub const INLINETYPE_DELETE: &str = "Delete";
pub const INLINETYPE_CODE: &str = "Code";
pub const INLINETYPE_LINK: &str = "Link";
pub const INLINETYPE_IMAGE: &str = "Image";
pub const INLINETYPE_SPAN: &str = "Span";
pub const INLINETYPE_MATH: &str = "Math";
pub const INLINETYPE_RAWINLINE: &str = "RawInline";
pub const INLINETYPE_FOOTNOTEREF: &str = "FootnoteRef";
pub const INLINETYPE_SYMBOL: &str = "Symbol";

// RelationshipKind enum values
pub const RELATIONSHIPKIND_FOOTNOTEREFERENCE: &str = "FootnoteReference";
pub const RELATIONSHIPKIND_CITATIONREFERENCE: &str = "CitationReference";
pub const RELATIONSHIPKIND_INTERNALLINK: &str = "InternalLink";
pub const RELATIONSHIPKIND_CAPTION: &str = "Caption";
pub const RELATIONSHIPKIND_LABEL: &str = "Label";
pub const RELATIONSHIPKIND_TOCENTRY: &str = "TocEntry";
pub const RELATIONSHIPKIND_CROSSREFERENCE: &str = "CrossReference";

// ContentLayer enum values
pub const CONTENTLAYER_BODY: &str = "Body";
pub const CONTENTLAYER_HEADER: &str = "Header";
pub const CONTENTLAYER_FOOTER: &str = "Footer";
pub const CONTENTLAYER_FOOTNOTE: &str = "Footnote";

// NodeContent enum values
pub const NODECONTENT_TITLE: &str = "Title";
pub const NODECONTENT_HEADING: &str = "Heading";
pub const NODECONTENT_PARAGRAPH: &str = "Paragraph";
pub const NODECONTENT_LIST: &str = "List";
pub const NODECONTENT_LISTITEM: &str = "ListItem";
pub const NODECONTENT_TABLE: &str = "Table";
pub const NODECONTENT_IMAGE: &str = "Image";
pub const NODECONTENT_CODE: &str = "Code";
pub const NODECONTENT_QUOTE: &str = "Quote";
pub const NODECONTENT_FORMULA: &str = "Formula";
pub const NODECONTENT_FOOTNOTE: &str = "Footnote";
pub const NODECONTENT_GROUP: &str = "Group";
pub const NODECONTENT_PAGEBREAK: &str = "PageBreak";
pub const NODECONTENT_SLIDE: &str = "Slide";
pub const NODECONTENT_DEFINITIONLIST: &str = "DefinitionList";
pub const NODECONTENT_DEFINITIONITEM: &str = "DefinitionItem";
pub const NODECONTENT_CITATION: &str = "Citation";
pub const NODECONTENT_ADMONITION: &str = "Admonition";
pub const NODECONTENT_RAWBLOCK: &str = "RawBlock";
pub const NODECONTENT_METADATABLOCK: &str = "MetadataBlock";

// AnnotationKind enum values
pub const ANNOTATIONKIND_BOLD: &str = "Bold";
pub const ANNOTATIONKIND_ITALIC: &str = "Italic";
pub const ANNOTATIONKIND_UNDERLINE: &str = "Underline";
pub const ANNOTATIONKIND_STRIKETHROUGH: &str = "Strikethrough";
pub const ANNOTATIONKIND_CODE: &str = "Code";
pub const ANNOTATIONKIND_SUBSCRIPT: &str = "Subscript";
pub const ANNOTATIONKIND_SUPERSCRIPT: &str = "Superscript";
pub const ANNOTATIONKIND_LINK: &str = "Link";
pub const ANNOTATIONKIND_HIGHLIGHT: &str = "Highlight";
pub const ANNOTATIONKIND_COLOR: &str = "Color";
pub const ANNOTATIONKIND_FONTSIZE: &str = "FontSize";
pub const ANNOTATIONKIND_CUSTOM: &str = "Custom";

// ChunkType enum values
pub const CHUNKTYPE_HEADING: &str = "Heading";
pub const CHUNKTYPE_PARTYLIST: &str = "PartyList";
pub const CHUNKTYPE_DEFINITIONS: &str = "Definitions";
pub const CHUNKTYPE_OPERATIVECLAUSE: &str = "OperativeClause";
pub const CHUNKTYPE_SIGNATUREBLOCK: &str = "SignatureBlock";
pub const CHUNKTYPE_SCHEDULE: &str = "Schedule";
pub const CHUNKTYPE_TABLELIKE: &str = "TableLike";
pub const CHUNKTYPE_FORMULA: &str = "Formula";
pub const CHUNKTYPE_CODEBLOCK: &str = "CodeBlock";
pub const CHUNKTYPE_IMAGE: &str = "Image";
pub const CHUNKTYPE_ORGCHART: &str = "OrgChart";
pub const CHUNKTYPE_DIAGRAM: &str = "Diagram";
pub const CHUNKTYPE_UNKNOWN: &str = "Unknown";

// ElementType enum values
pub const ELEMENTTYPE_TITLE: &str = "Title";
pub const ELEMENTTYPE_NARRATIVETEXT: &str = "NarrativeText";
pub const ELEMENTTYPE_HEADING: &str = "Heading";
pub const ELEMENTTYPE_LISTITEM: &str = "ListItem";
pub const ELEMENTTYPE_TABLE: &str = "Table";
pub const ELEMENTTYPE_IMAGE: &str = "Image";
pub const ELEMENTTYPE_PAGEBREAK: &str = "PageBreak";
pub const ELEMENTTYPE_CODEBLOCK: &str = "CodeBlock";
pub const ELEMENTTYPE_BLOCKQUOTE: &str = "BlockQuote";
pub const ELEMENTTYPE_FOOTER: &str = "Footer";
pub const ELEMENTTYPE_HEADER: &str = "Header";

// FormatMetadata enum values
pub const FORMATMETADATA_PDF: &str = "Pdf";
pub const FORMATMETADATA_DOCX: &str = "Docx";
pub const FORMATMETADATA_EXCEL: &str = "Excel";
pub const FORMATMETADATA_EMAIL: &str = "Email";
pub const FORMATMETADATA_PPTX: &str = "Pptx";
pub const FORMATMETADATA_ARCHIVE: &str = "Archive";
pub const FORMATMETADATA_IMAGE: &str = "Image";
pub const FORMATMETADATA_XML: &str = "Xml";
pub const FORMATMETADATA_TEXT: &str = "Text";
pub const FORMATMETADATA_HTML: &str = "Html";
pub const FORMATMETADATA_OCR: &str = "Ocr";
pub const FORMATMETADATA_CSV: &str = "Csv";
pub const FORMATMETADATA_BIBTEX: &str = "Bibtex";
pub const FORMATMETADATA_CITATION: &str = "Citation";
pub const FORMATMETADATA_FICTIONBOOK: &str = "FictionBook";
pub const FORMATMETADATA_DBF: &str = "Dbf";
pub const FORMATMETADATA_JATS: &str = "Jats";
pub const FORMATMETADATA_EPUB: &str = "Epub";
pub const FORMATMETADATA_PST: &str = "Pst";
pub const FORMATMETADATA_CODE: &str = "Code";

// TextDirection enum values
pub const TEXTDIRECTION_LEFTTORIGHT: &str = "LeftToRight";
pub const TEXTDIRECTION_RIGHTTOLEFT: &str = "RightToLeft";
pub const TEXTDIRECTION_AUTO: &str = "Auto";

// LinkType enum values
pub const LINKTYPE_ANCHOR: &str = "Anchor";
pub const LINKTYPE_INTERNAL: &str = "Internal";
pub const LINKTYPE_EXTERNAL: &str = "External";
pub const LINKTYPE_EMAIL: &str = "Email";
pub const LINKTYPE_PHONE: &str = "Phone";
pub const LINKTYPE_OTHER: &str = "Other";

// ImageType enum values
pub const IMAGETYPE_DATAURI: &str = "DataUri";
pub const IMAGETYPE_INLINESVG: &str = "InlineSvg";
pub const IMAGETYPE_EXTERNAL: &str = "External";
pub const IMAGETYPE_RELATIVE: &str = "Relative";

// StructuredDataType enum values
pub const STRUCTUREDDATATYPE_JSONLD: &str = "JsonLd";
pub const STRUCTUREDDATATYPE_MICRODATA: &str = "Microdata";
pub const STRUCTUREDDATATYPE_RDFA: &str = "RDFa";

// OcrBoundingGeometry enum values
pub const OCRBOUNDINGGEOMETRY_RECTANGLE: &str = "Rectangle";
pub const OCRBOUNDINGGEOMETRY_QUADRILATERAL: &str = "Quadrilateral";

// OcrElementLevel enum values
pub const OCRELEMENTLEVEL_WORD: &str = "Word";
pub const OCRELEMENTLEVEL_LINE: &str = "Line";
pub const OCRELEMENTLEVEL_BLOCK: &str = "Block";
pub const OCRELEMENTLEVEL_PAGE: &str = "Page";

// PageUnitType enum values
pub const PAGEUNITTYPE_PAGE: &str = "Page";
pub const PAGEUNITTYPE_SLIDE: &str = "Slide";
pub const PAGEUNITTYPE_SHEET: &str = "Sheet";

// UriKind enum values
pub const URIKIND_HYPERLINK: &str = "Hyperlink";
pub const URIKIND_IMAGE: &str = "Image";
pub const URIKIND_ANCHOR: &str = "Anchor";
pub const URIKIND_CITATION: &str = "Citation";
pub const URIKIND_REFERENCE: &str = "Reference";
pub const URIKIND_EMAIL: &str = "Email";

// PoolError enum values
pub const POOLERROR_LOCKPOISONED: &str = "LockPoisoned";

// KeywordAlgorithm enum values
pub const KEYWORDALGORITHM_YAKE: &str = "Yake";
pub const KEYWORDALGORITHM_RAKE: &str = "Rake";

// PSMMode enum values
pub const PSMMODE_OSDONLY: &str = "OsdOnly";
pub const PSMMODE_AUTOOSD: &str = "AutoOsd";
pub const PSMMODE_AUTOONLY: &str = "AutoOnly";
pub const PSMMODE_AUTO: &str = "Auto";
pub const PSMMODE_SINGLECOLUMN: &str = "SingleColumn";
pub const PSMMODE_SINGLEBLOCKVERTICAL: &str = "SingleBlockVertical";
pub const PSMMODE_SINGLEBLOCK: &str = "SingleBlock";
pub const PSMMODE_SINGLELINE: &str = "SingleLine";
pub const PSMMODE_SINGLEWORD: &str = "SingleWord";
pub const PSMMODE_CIRCLEWORD: &str = "CircleWord";
pub const PSMMODE_SINGLECHAR: &str = "SingleChar";

// PaddleLanguage enum values
pub const PADDLELANGUAGE_ENGLISH: &str = "English";
pub const PADDLELANGUAGE_CHINESE: &str = "Chinese";
pub const PADDLELANGUAGE_JAPANESE: &str = "Japanese";
pub const PADDLELANGUAGE_KOREAN: &str = "Korean";
pub const PADDLELANGUAGE_GERMAN: &str = "German";
pub const PADDLELANGUAGE_FRENCH: &str = "French";
pub const PADDLELANGUAGE_LATIN: &str = "Latin";
pub const PADDLELANGUAGE_CYRILLIC: &str = "Cyrillic";
pub const PADDLELANGUAGE_TRADITIONALCHINESE: &str = "TraditionalChinese";
pub const PADDLELANGUAGE_THAI: &str = "Thai";
pub const PADDLELANGUAGE_GREEK: &str = "Greek";
pub const PADDLELANGUAGE_EASTSLAVIC: &str = "EastSlavic";
pub const PADDLELANGUAGE_ARABIC: &str = "Arabic";
pub const PADDLELANGUAGE_DEVANAGARI: &str = "Devanagari";
pub const PADDLELANGUAGE_TAMIL: &str = "Tamil";
pub const PADDLELANGUAGE_TELUGU: &str = "Telugu";

// LayoutClass enum values
pub const LAYOUTCLASS_CAPTION: &str = "Caption";
pub const LAYOUTCLASS_FOOTNOTE: &str = "Footnote";
pub const LAYOUTCLASS_FORMULA: &str = "Formula";
pub const LAYOUTCLASS_LISTITEM: &str = "ListItem";
pub const LAYOUTCLASS_PAGEFOOTER: &str = "PageFooter";
pub const LAYOUTCLASS_PAGEHEADER: &str = "PageHeader";
pub const LAYOUTCLASS_PICTURE: &str = "Picture";
pub const LAYOUTCLASS_SECTIONHEADER: &str = "SectionHeader";
pub const LAYOUTCLASS_TABLE: &str = "Table";
pub const LAYOUTCLASS_TEXT: &str = "Text";
pub const LAYOUTCLASS_TITLE: &str = "Title";
pub const LAYOUTCLASS_DOCUMENTINDEX: &str = "DocumentIndex";
pub const LAYOUTCLASS_CODE: &str = "Code";
pub const LAYOUTCLASS_CHECKBOXSELECTED: &str = "CheckboxSelected";
pub const LAYOUTCLASS_CHECKBOXUNSELECTED: &str = "CheckboxUnselected";
pub const LAYOUTCLASS_FORM: &str = "Form";
pub const LAYOUTCLASS_KEYVALUEREGION: &str = "KeyValueRegion";

#[php_class]
#[php(name = "Kreuzberg\\KreuzbergApi")]
pub struct KreuzbergApi;

#[php_impl]
impl KreuzbergApi {
    pub fn get_cache_metadata(cache_dir: String) -> PhpResult<String> {
        let result = kreuzberg::cache::get_cache_metadata(&cache_dir)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn cleanup_cache(
        cache_dir: String,
        max_age_days: f64,
        max_size_mb: f64,
        target_size_ratio: f64,
    ) -> PhpResult<String> {
        let result = kreuzberg::cache::cleanup_cache(&cache_dir, max_age_days, max_size_mb, target_size_ratio)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn smart_cleanup_cache(
        cache_dir: String,
        max_age_days: f64,
        max_size_mb: f64,
        min_free_space_mb: f64,
    ) -> PhpResult<String> {
        let result = kreuzberg::cache::smart_cleanup_cache(&cache_dir, max_age_days, max_size_mb, min_free_space_mb)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn is_cache_valid(cache_path: String, max_age_days: f64) -> bool {
        kreuzberg::cache::is_cache_valid(&cache_path, max_age_days)
    }

    pub fn clear_cache_directory(cache_dir: String) -> PhpResult<String> {
        let result = kreuzberg::cache::clear_cache_directory(&cache_dir)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn batch_cleanup_caches(
        cache_dirs: Vec<String>,
        max_age_days: f64,
        max_size_mb: f64,
        min_free_space_mb: f64,
    ) -> PhpResult<Vec<String>> {
        let cache_dirs_refs: Vec<&str> = cache_dirs.iter().map(|s| s.as_str()).collect();
        let result =
            kreuzberg::cache::batch_cleanup_caches(&cache_dirs_refs, max_age_days, max_size_mb, min_free_space_mb)
                .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn generate_cache_key(parts: Vec<String>) -> String {
        let parts_refs: Vec<&str> = parts.iter().map(|s| s.as_str()).collect();
        kreuzberg::cache::generate_cache_key(&parts_refs)
    }

    pub fn blake3_hash_bytes(data: Vec<u8>) -> String {
        kreuzberg::cache::blake3_hash_bytes(&data)
    }

    pub fn blake3_hash_file(path: String) -> PhpResult<String> {
        let result = kreuzberg::cache::blake3_hash_file(std::path::Path::new(&path))
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn get_available_disk_space(path: String) -> PhpResult<f64> {
        let result = kreuzberg::cache::get_available_disk_space(&path)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn fast_hash(data: Vec<u8>) -> i64 {
        kreuzberg::cache::fast_hash(&data) as i64
    }

    pub fn validate_cache_key(key: String) -> bool {
        kreuzberg::cache::validate_cache_key(&key)
    }

    pub fn filter_old_cache_entries(cache_times: Vec<f64>, current_time: f64, max_age_seconds: f64) -> Vec<i64> {
        kreuzberg::cache::filter_old_cache_entries(&cache_times[..], current_time, max_age_seconds)
            .into_iter()
            .map(|v| v as i64)
            .collect()
    }

    pub fn sort_cache_by_access_time(entries: Vec<String>) -> Vec<String> {
        kreuzberg::cache::sort_cache_by_access_time(entries)
    }

    pub fn sanitize_namespace(namespace: String) -> Option<String> {
        kreuzberg::cache::sanitize_namespace(&namespace)
    }

    pub fn is_batch_mode() -> bool {
        kreuzberg::core::batch_mode::is_batch_mode()
    }

    pub fn resolve_thread_budget(config: Option<String>) -> i64 {
        kreuzberg::core::config::concurrency::resolve_thread_budget(config.as_deref()) as i64
    }

    pub fn init_thread_pools(budget: i64) -> () {
        kreuzberg::core::config::concurrency::init_thread_pools(budget as usize)
    }

    pub fn merge_config_json(base: &ExtractionConfig, override_json: String) -> PhpResult<ExtractionConfig> {
        let base_core: kreuzberg::ExtractionConfig = base.clone().into();
        let result = kreuzberg::core::config::merge::merge_config_json(&base_core, &override_json)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn build_config_from_json(
        base: &ExtractionConfig,
        override_json: Option<String>,
    ) -> PhpResult<ExtractionConfig> {
        let base_core: kreuzberg::ExtractionConfig = base.clone().into();
        let result = kreuzberg::core::config::merge::build_config_from_json(&base_core, override_json.as_deref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn validate_port(port: u16) -> PhpResult<()> {
        let result = kreuzberg::core::config_validation::validate_port(port)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_host(host: String) -> PhpResult<()> {
        let result = kreuzberg::core::config_validation::validate_host(&host)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_cors_origin(origin: String) -> PhpResult<()> {
        let result = kreuzberg::core::config_validation::validate_cors_origin(&origin)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_upload_size(size: i64) -> PhpResult<()> {
        let result = kreuzberg::core::config_validation::validate_upload_size(size as usize)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_binarization_method(method: String) -> PhpResult<()> {
        let result = kreuzberg::core::validate_binarization_method(&method)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_token_reduction_level(level: String) -> PhpResult<()> {
        let result = kreuzberg::core::validate_token_reduction_level(&level)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_ocr_backend(backend: String) -> PhpResult<()> {
        let result = kreuzberg::core::validate_ocr_backend(&backend)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_language_code(code: String) -> PhpResult<()> {
        let result = kreuzberg::core::validate_language_code(&code)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_tesseract_psm(psm: i32) -> PhpResult<()> {
        let result = kreuzberg::core::validate_tesseract_psm(psm)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_tesseract_oem(oem: i32) -> PhpResult<()> {
        let result = kreuzberg::core::validate_tesseract_oem(oem)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_output_format(format: String) -> PhpResult<()> {
        let result = kreuzberg::core::validate_output_format(&format)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_confidence(confidence: f64) -> PhpResult<()> {
        let result = kreuzberg::core::validate_confidence(confidence)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_dpi(dpi: i32) -> PhpResult<()> {
        let result = kreuzberg::core::validate_dpi(dpi)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_chunking_params(max_chars: i64, max_overlap: i64) -> PhpResult<()> {
        let result = kreuzberg::core::validate_chunking_params(max_chars as usize, max_overlap as usize)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_llm_config_model(model: String) -> PhpResult<()> {
        let result = kreuzberg::core::config_validation::validate_llm_config_model(&model)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_vlm_backend_config(backend: String, vlm_config: Option<&LlmConfig>) -> PhpResult<()> {
        let vlm_config_core: Option<kreuzberg::LlmConfig> = vlm_config.map(|v| v.clone().into());
        let result =
            kreuzberg::core::config_validation::validate_vlm_backend_config(&backend, vlm_config_core.as_ref())
                .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_structured_extraction_schema(schema: String, llm_model: String) -> PhpResult<()> {
        let result = kreuzberg::core::config_validation::validate_structured_extraction_schema(schema, &llm_model)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_bytes_async(
        content: Vec<u8>,
        mime_type: String,
        config: &ExtractionConfig,
    ) -> PhpResult<ExtractionResult> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: extract_bytes_async".to_string(),
        ))
    }

    pub fn extract_file_async(
        path: String,
        mime_type: Option<String>,
        config: &ExtractionConfig,
    ) -> PhpResult<ExtractionResult> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: extract_file_async".to_string(),
        ))
    }

    pub fn get_pool_sizing_hint(file_size: i64, mime_type: String) -> String {
        kreuzberg::core::extractor::get_pool_sizing_hint(file_size as u64, &mime_type)
    }

    pub fn extract_file_sync(
        path: String,
        mime_type: Option<String>,
        config: &ExtractionConfig,
    ) -> PhpResult<ExtractionResult> {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        let result = kreuzberg::extract_file_sync(path, mime_type.as_deref(), &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn extract_bytes_sync(
        content: Vec<u8>,
        mime_type: String,
        config: &ExtractionConfig,
    ) -> PhpResult<ExtractionResult> {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        let result = kreuzberg::extract_bytes_sync(&content, &mime_type, &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn batch_extract_file_sync(items: Vec<String>, config: &ExtractionConfig) -> PhpResult<Vec<ExtractionResult>> {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        let result = kreuzberg::batch_extract_file_sync(items, &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn batch_extract_bytes_sync(items: Vec<String>, config: &ExtractionConfig) -> PhpResult<Vec<ExtractionResult>> {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        let result = kreuzberg::batch_extract_bytes_sync(items, &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn batch_extract_file_async(items: Vec<String>, config: &ExtractionConfig) -> PhpResult<Vec<ExtractionResult>> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: batch_extract_file_async".to_string(),
        ))
    }

    pub fn batch_extract_bytes_async(
        items: Vec<String>,
        config: &ExtractionConfig,
    ) -> PhpResult<Vec<ExtractionResult>> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: batch_extract_bytes_async".to_string(),
        ))
    }

    pub fn is_valid_format_field(field: String) -> bool {
        kreuzberg::is_valid_format_field(&field)
    }

    pub fn open_file_bytes(path: String) -> PhpResult<String> {
        let result = kreuzberg::core::io::open_file_bytes(std::path::Path::new(&path))
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn read_file_async_async(path: String) -> PhpResult<Vec<u8>> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: read_file_async_async".to_string(),
        ))
    }

    pub fn read_file_sync(path: String) -> PhpResult<Vec<u8>> {
        let result = kreuzberg::core::io::read_file_sync(path)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn file_exists(path: String) -> bool {
        kreuzberg::core::io::file_exists(path)
    }

    pub fn validate_file_exists(path: String) -> PhpResult<()> {
        let result = kreuzberg::core::io::validate_file_exists(path)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn find_files_by_extension(dir: String, extension: String, recursive: bool) -> PhpResult<Vec<String>> {
        let result = kreuzberg::core::io::find_files_by_extension(dir, &extension, recursive)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn detect_mime_type(path: String, check_exists: bool) -> PhpResult<String> {
        let result = kreuzberg::detect_mime_type(path, check_exists)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_mime_type(mime_type: String) -> PhpResult<String> {
        let result = kreuzberg::validate_mime_type(&mime_type)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn detect_or_validate(path: Option<String>, mime_type: Option<String>) -> PhpResult<String> {
        let result = kreuzberg::detect_or_validate(path.as_deref(), mime_type.as_deref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn detect_mime_type_from_bytes(content: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::detect_mime_type_from_bytes(&content)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn get_extensions_for_mime(mime_type: String) -> PhpResult<Vec<String>> {
        let result = kreuzberg::get_extensions_for_mime(&mime_type)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn list_supported_formats() -> Vec<SupportedFormat> {
        kreuzberg::list_supported_formats()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn clear_processor_cache() -> PhpResult<()> {
        let result = kreuzberg::core::pipeline::clear_processor_cache()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn run_pipeline_sync(doc: String, config: &ExtractionConfig) -> PhpResult<ExtractionResult> {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        let result = kreuzberg::core::pipeline::run_pipeline_sync(doc, &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn is_page_text_blank(text: String) -> bool {
        kreuzberg::extraction::blank_detection::is_page_text_blank(&text)
    }

    pub fn resolve_relationships(doc: String) -> () {
        kreuzberg::extraction::derive::resolve_relationships(&doc)
    }

    pub fn parse_json(data: Vec<u8>, config: Option<String>) -> PhpResult<StructuredDataResult> {
        let result = kreuzberg::extraction::parse_json(&data, config)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn parse_jsonl(data: Vec<u8>, config: Option<String>) -> PhpResult<StructuredDataResult> {
        let result = kreuzberg::extraction::structured::parse_jsonl(&data, config)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn parse_yaml(data: Vec<u8>) -> PhpResult<StructuredDataResult> {
        let result = kreuzberg::extraction::parse_yaml(&data)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn parse_toml(data: Vec<u8>) -> PhpResult<StructuredDataResult> {
        let result = kreuzberg::extraction::parse_toml(&data)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn parse_text(text_bytes: Vec<u8>, is_markdown: bool) -> PhpResult<TextExtractionResult> {
        let result = kreuzberg::extraction::parse_text(&text_bytes, is_markdown)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn transform_to_document_structure(result: &ExtractionResult) -> DocumentStructure {
        let result_core: kreuzberg::ExtractionResult = result.clone().into();
        kreuzberg::extraction::transform_to_document_structure(&result_core).into()
    }

    pub fn detect_list_items(text: String) -> Vec<String> {
        kreuzberg::extraction::detect_list_items(&text)
    }

    pub fn generate_element_id(text: String, element_type: String, page_number: Option<i64>) -> String {
        let element_type_core: kreuzberg::ElementType = element_type.clone().into();
        kreuzberg::extraction::generate_element_id(&text, element_type_core, page_number.map(|v| v as usize))
    }

    pub fn transform_extraction_result_to_elements(result: &ExtractionResult) -> Vec<Element> {
        let result_core: kreuzberg::ExtractionResult = result.clone().into();
        kreuzberg::extraction::transform_extraction_result_to_elements(&result_core)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn parse_body_text(data: Vec<u8>, is_compressed: bool) -> PhpResult<Vec<String>> {
        let result = kreuzberg::extraction::hwp::parser::parse_body_text(data, is_compressed)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn decompress_stream(data: Vec<u8>) -> PhpResult<Vec<u8>> {
        let result = kreuzberg::extraction::hwp::reader::decompress_stream(&data)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_hwp_text(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::hwp::extract_hwp_text(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn load_image_for_ocr(image_bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::image::load_image_for_ocr(&image_bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_image_metadata(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_image_metadata(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_text_from_image_with_ocr(
        bytes: Vec<u8>,
        mime_type: String,
        ocr_result: String,
        page_config: Option<&PageConfig>,
    ) -> PhpResult<ImageOcrResult> {
        let page_config_core: Option<kreuzberg::PageConfig> = page_config.map(|v| v.clone().into());
        let result = kreuzberg::extraction::image::extract_text_from_image_with_ocr(
            &bytes,
            &mime_type,
            ocr_result,
            page_config_core.as_ref(),
        )
        .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn estimate_content_capacity(file_size: i64, format: String) -> i64 {
        kreuzberg::extraction::estimate_content_capacity(file_size as u64, &format) as i64
    }

    pub fn estimate_html_markdown_capacity(html_size: i64) -> i64 {
        kreuzberg::extraction::estimate_html_markdown_capacity(html_size as u64) as i64
    }

    pub fn estimate_spreadsheet_capacity(file_size: i64) -> i64 {
        kreuzberg::extraction::estimate_spreadsheet_capacity(file_size as u64) as i64
    }

    pub fn estimate_presentation_capacity(file_size: i64) -> i64 {
        kreuzberg::extraction::estimate_presentation_capacity(file_size as u64) as i64
    }

    pub fn estimate_table_markdown_capacity(row_count: i64, col_count: i64) -> i64 {
        kreuzberg::extraction::estimate_table_markdown_capacity(row_count as usize, col_count as usize) as i64
    }

    pub fn decompress_gzip(bytes: Vec<u8>, limits: String) -> PhpResult<Vec<u8>> {
        let result = kreuzberg::extraction::archive::decompress_gzip(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_gzip(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::archive::extract_gzip(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_gzip_metadata(bytes: Vec<u8>, limits: String) -> PhpResult<ArchiveMetadata> {
        let result = kreuzberg::extraction::archive::extract_gzip_metadata(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn extract_gzip_text_content(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::archive::extract_gzip_text_content(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_gzip_with_bytes(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::archive::extract_gzip_with_bytes(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_7z_metadata(bytes: Vec<u8>, limits: String) -> PhpResult<ArchiveMetadata> {
        let result = kreuzberg::extraction::extract_7z_metadata(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn extract_7z_text_content(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_7z_text_content(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_7z_file_bytes(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::archive::extract_7z_file_bytes(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_tar_metadata(bytes: Vec<u8>, limits: String) -> PhpResult<ArchiveMetadata> {
        let result = kreuzberg::extraction::extract_tar_metadata(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn extract_tar_text_content(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_tar_text_content(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_tar_file_bytes(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::archive::extract_tar_file_bytes(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_zip_metadata(bytes: Vec<u8>, limits: String) -> PhpResult<ArchiveMetadata> {
        let result = kreuzberg::extraction::extract_zip_metadata(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn extract_zip_text_content(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_zip_text_content(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_zip_file_bytes(bytes: Vec<u8>, limits: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::archive::extract_zip_file_bytes(&bytes, &limits)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn parse_eml_content(data: Vec<u8>) -> PhpResult<EmailExtractionResult> {
        let result = kreuzberg::extraction::parse_eml_content(&data)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn parse_msg_content(data: Vec<u8>, fallback_codepage: Option<u32>) -> PhpResult<EmailExtractionResult> {
        let result = kreuzberg::extraction::parse_msg_content(&data, fallback_codepage)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn extract_email_content(
        data: Vec<u8>,
        mime_type: String,
        fallback_codepage: Option<u32>,
    ) -> PhpResult<EmailExtractionResult> {
        let result = kreuzberg::extraction::extract_email_content(&data, &mime_type, fallback_codepage)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn build_email_text_output(result: &EmailExtractionResult) -> String {
        let result_core: kreuzberg::EmailExtractionResult = result.clone().into();
        kreuzberg::extraction::build_email_text_output(&result_core)
    }

    pub fn extract_pst_messages(pst_data: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_pst_messages(&pst_data)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn read_excel_file(file_path: String) -> PhpResult<ExcelWorkbook> {
        let result = kreuzberg::extraction::read_excel_file(&file_path)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn read_excel_bytes(data: Vec<u8>, file_extension: String) -> PhpResult<ExcelWorkbook> {
        let result = kreuzberg::extraction::read_excel_bytes(&data, &file_extension)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn excel_to_text(workbook: &ExcelWorkbook) -> String {
        let workbook_core: kreuzberg::ExcelWorkbook = workbook.clone().into();
        kreuzberg::extraction::excel::excel_to_text(&workbook_core)
    }

    pub fn excel_to_markdown(workbook: &ExcelWorkbook) -> String {
        let workbook_core: kreuzberg::ExcelWorkbook = workbook.clone().into();
        kreuzberg::extraction::excel_to_markdown(&workbook_core)
    }

    pub fn convert_html_to_markdown(
        html: String,
        options: Option<String>,
        output_format: Option<String>,
    ) -> PhpResult<String> {
        let result = kreuzberg::extraction::convert_html_to_markdown(&html, options, output_format)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn convert_html_to_markdown_with_metadata(
        html: String,
        options: Option<String>,
        output_format: Option<String>,
    ) -> PhpResult<String> {
        let result = kreuzberg::extraction::html::convert_html_to_markdown_with_metadata(&html, options, output_format)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn convert_html_to_markdown_with_tables(
        html: String,
        options: Option<String>,
        output_format: Option<String>,
    ) -> PhpResult<String> {
        let result = kreuzberg::extraction::html::convert_html_to_markdown_with_tables(&html, options, output_format)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_html_inline_images(html: String, options: Option<String>) -> PhpResult<Vec<String>> {
        let result = kreuzberg::extraction::html::extract_html_inline_images(&html, options)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_doc_text(content: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_doc_text(&content)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn collect_and_convert_omath_para(reader: String) -> String {
        kreuzberg::extraction::docx::math::collect_and_convert_omath_para(&reader)
    }

    pub fn collect_and_convert_omath(reader: String) -> String {
        kreuzberg::extraction::docx::math::collect_and_convert_omath(&reader)
    }

    pub fn parse_document(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::docx::parser::parse_document(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_text_from_bytes(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::docx::parser::extract_text_from_bytes(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn parse_section_properties(node: String) -> String {
        kreuzberg::extraction::docx::section::parse_section_properties(&node)
    }

    pub fn parse_section_properties_streaming(reader: String) -> String {
        kreuzberg::extraction::docx::section::parse_section_properties_streaming(&reader)
    }

    pub fn parse_styles_xml(xml: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::docx::styles::parse_styles_xml(&xml)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn parse_row_properties(reader: String) -> String {
        kreuzberg::extraction::docx::table::parse_row_properties(&reader)
    }

    pub fn parse_cell_properties(reader: String) -> String {
        kreuzberg::extraction::docx::table::parse_cell_properties(&reader)
    }

    pub fn parse_theme_xml(xml: String) -> PhpResult<String> {
        let result = kreuzberg::extraction::docx::theme::parse_theme_xml(&xml)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_text(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::docx::extract_text(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_text_with_page_breaks(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::docx::extract_text_with_page_breaks(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn detect_page_breaks_from_docx(bytes: Vec<u8>) -> PhpResult<Option<Vec<PageBoundary>>> {
        let result = kreuzberg::extraction::docx::detect_page_breaks_from_docx(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.map(|v| v.into_iter().map(Into::into).collect()))
    }

    pub fn detect_table_page_numbers(bytes: Vec<u8>) -> PhpResult<Vec<i64>> {
        let result = kreuzberg::extraction::docx::detect_table_page_numbers(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(|v| v as i64).collect())
    }

    pub fn extract_ooxml_embedded_objects_async(
        zip_bytes: Vec<u8>,
        embeddings_prefix: String,
        source_label: String,
        config: &ExtractionConfig,
    ) -> String {
        String::from("[unimplemented: extract_ooxml_embedded_objects_async]")
    }

    pub fn detect_image_format(data: Vec<u8>) -> String {
        kreuzberg::extraction::image_format::detect_image_format(&data)
    }

    pub fn process_images_with_ocr_async(
        images: Vec<ExtractedImage>,
        config: &ExtractionConfig,
    ) -> PhpResult<Vec<ExtractedImage>> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: process_images_with_ocr_async".to_string(),
        ))
    }

    pub fn extract_ppt_text(content: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_ppt_text(&content)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_ppt_text_with_options(content: Vec<u8>, include_master_slides: bool) -> PhpResult<String> {
        let result = kreuzberg::extraction::extract_ppt_text_with_options(&content, include_master_slides)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_pptx_from_path(path: String, options: String) -> PhpResult<PptxExtractionResult> {
        let result = kreuzberg::extraction::extract_pptx_from_path(&path, &options)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn extract_pptx_from_bytes(data: Vec<u8>, options: String) -> PhpResult<PptxExtractionResult> {
        let result = kreuzberg::extraction::extract_pptx_from_bytes(&data, &options)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn parse_xml_svg(xml_bytes: Vec<u8>, preserve_whitespace: bool) -> PhpResult<XmlExtractionResult> {
        let result = kreuzberg::extraction::xml::parse_xml_svg(&xml_bytes, preserve_whitespace)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn parse_xml(xml_bytes: Vec<u8>, preserve_whitespace: bool) -> PhpResult<XmlExtractionResult> {
        let result = kreuzberg::extraction::parse_xml(&xml_bytes, preserve_whitespace)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn cells_to_text(cells: Vec<Vec<String>>) -> String {
        kreuzberg::extraction::cells_to_text(&cells[..])
    }

    pub fn cells_to_markdown(cells: Vec<Vec<String>>) -> String {
        kreuzberg::extraction::cells_to_markdown(&cells[..])
    }

    pub fn parse_jotdown_attributes(attrs: String) -> String {
        kreuzberg::extractors::djot_format::attributes::parse_jotdown_attributes(&attrs)
    }

    pub fn render_attributes(attrs: String) -> String {
        kreuzberg::extractors::djot_format::attributes::render_attributes(&attrs)
    }

    pub fn djot_content_to_djot(content: &DjotContent) -> String {
        let content_core: kreuzberg::DjotContent = content.clone().into();
        kreuzberg::extractors::djot_format::djot_content_to_djot(&content_core)
    }

    pub fn extraction_result_to_djot(result: &ExtractionResult) -> PhpResult<String> {
        let result_core: kreuzberg::ExtractionResult = result.clone().into();
        let result = kreuzberg::extractors::djot_format::extraction_result_to_djot(&result_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn djot_to_html(djot_source: String) -> PhpResult<String> {
        let result = kreuzberg::extractors::djot_format::djot_to_html(&djot_source)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_tables_from_events(events: Vec<String>) -> Vec<String> {
        let events_refs: Vec<&str> = events.iter().map(|s| s.as_str()).collect();
        kreuzberg::extractors::djot_format::parsing::extract_tables_from_events(&events_refs)
    }

    pub fn extract_text_from_events(events: Vec<String>) -> String {
        let events_refs: Vec<&str> = events.iter().map(|s| s.as_str()).collect();
        kreuzberg::extractors::djot_format::parsing::extract_text_from_events(&events_refs)
    }

    pub fn render_block_to_djot(block: &FormattedBlock, indent_level: i64) -> String {
        let block_core: kreuzberg::FormattedBlock = block.clone().into();
        kreuzberg::extractors::djot_format::rendering::render_block_to_djot(&block_core, indent_level as usize)
    }

    pub fn render_list_item(item: &FormattedBlock, indent: String, marker: String) -> String {
        let item_core: kreuzberg::FormattedBlock = item.clone().into();
        kreuzberg::extractors::djot_format::rendering::render_list_item(&item_core, &indent, &marker)
    }

    pub fn extract_frontmatter(content: String) -> String {
        kreuzberg::extractors::frontmatter_utils::extract_frontmatter(&content)
    }

    pub fn extract_title_from_content(content: String) -> Option<String> {
        kreuzberg::extractors::frontmatter_utils::extract_title_from_content(&content)
    }

    pub fn collect_iwa_paths(content: Vec<u8>) -> PhpResult<Vec<String>> {
        let result = kreuzberg::extractors::iwork::collect_iwa_paths(&content)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn read_iwa_file(content: Vec<u8>, path: String) -> PhpResult<Vec<u8>> {
        let result = kreuzberg::extractors::iwork::read_iwa_file(&content, &path)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn decode_iwa_stream(data: Vec<u8>) -> PhpResult<Vec<u8>> {
        let result = kreuzberg::extractors::iwork::decode_iwa_stream(&data)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_text_from_proto(data: Vec<u8>) -> Vec<String> {
        kreuzberg::extractors::iwork::extract_text_from_proto(&data)
    }

    pub fn extract_text_from_iwa_files(content: Vec<u8>, iwa_paths: Vec<String>) -> PhpResult<String> {
        let iwa_paths_refs: Vec<&str> = iwa_paths.iter().map(|s| s.as_str()).collect();
        let result = kreuzberg::extractors::iwork::extract_text_from_iwa_files(&content, &iwa_paths_refs)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_metadata_from_zip(content: Vec<u8>) -> Metadata {
        kreuzberg::extractors::iwork::extract_metadata_from_zip(&content).into()
    }

    pub fn dedup_text(texts: Vec<String>) -> Vec<String> {
        kreuzberg::extractors::iwork::dedup_text(texts)
    }

    pub fn evaluate_native_text_for_ocr(
        native_text: String,
        page_count: Option<i64>,
        thresholds: &OcrQualityThresholds,
    ) -> OcrFallbackDecision {
        let thresholds_core: kreuzberg::OcrQualityThresholds = thresholds.clone().into();
        kreuzberg::extractors::pdf::evaluate_native_text_for_ocr(
            &native_text,
            page_count.map(|v| v as usize),
            &thresholds_core,
        )
        .into()
    }

    pub fn evaluate_per_page_ocr(
        native_text: String,
        boundaries: Option<Vec<PageBoundary>>,
        page_count: Option<i64>,
        thresholds: &OcrQualityThresholds,
    ) -> OcrFallbackDecision {
        let boundaries_core: Option<Vec<kreuzberg::PageBoundary>> = boundaries
            .as_ref()
            .map(|v| v.iter().map(|x| x.clone().into()).collect());
        let thresholds_core: kreuzberg::OcrQualityThresholds = thresholds.clone().into();
        kreuzberg::extractors::pdf::evaluate_per_page_ocr(
            &native_text,
            boundaries_core.as_ref().map(|v| &v[..]),
            page_count.map(|v| v as usize),
            &thresholds_core,
        )
        .into()
    }

    pub fn hex_digit_to_u8(c: u8) -> Option<u8> {
        kreuzberg::extractors::rtf::hex_digit_to_u8(c)
    }

    pub fn parse_hex_byte(h1: u8, h2: u8) -> Option<u8> {
        kreuzberg::extractors::rtf::parse_hex_byte(h1, h2)
    }

    pub fn parse_rtf_control_word(chars: String) -> String {
        kreuzberg::extractors::rtf::parse_rtf_control_word(&chars)
    }

    pub fn normalize_whitespace(s: String) -> String {
        kreuzberg::extractors::rtf::normalize_whitespace(&s)
    }

    pub fn extract_pict_image(chars: String) -> String {
        kreuzberg::extractors::rtf::extract_pict_image(&chars)
    }

    pub fn parse_rtf_datetime(segment: String) -> Option<String> {
        kreuzberg::extractors::rtf::parse_rtf_datetime(&segment)
    }

    pub fn extract_rtf_metadata(rtf_content: String, extracted_text: String) -> String {
        kreuzberg::extractors::rtf::extract_rtf_metadata(&rtf_content, &extracted_text)
    }

    pub fn extract_rtf_formatting(content: String) -> String {
        kreuzberg::extractors::rtf::extract_rtf_formatting(&content)
    }

    pub fn spans_to_annotations(para_start: i64, para_end: i64, formatting: String) -> Vec<TextAnnotation> {
        kreuzberg::extractors::rtf::spans_to_annotations(para_start as usize, para_end as usize, &formatting)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn extract_text_from_rtf(content: String, plain: bool) -> String {
        kreuzberg::extractors::rtf::extract_text_from_rtf(&content, plain)
    }

    pub fn register_default_extractors() -> PhpResult<()> {
        let result = kreuzberg::extractors::register_default_extractors()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_panic_message(panic_info: String) -> String {
        kreuzberg::panic_context::extract_panic_message(&panic_info)
    }

    pub fn register_extractor(extractor: String) -> PhpResult<()> {
        let result = kreuzberg::plugins::register_extractor(extractor)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn unregister_extractor(name: String) -> PhpResult<()> {
        let result = kreuzberg::plugins::unregister_extractor(&name)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn list_extractors() -> PhpResult<Vec<String>> {
        let result = kreuzberg::plugins::list_extractors()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn clear_extractors() -> PhpResult<()> {
        let result = kreuzberg::plugins::clear_extractors()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn unregister_ocr_backend(name: String) -> PhpResult<()> {
        let result = kreuzberg::plugins::unregister_ocr_backend(&name)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn list_ocr_backends() -> PhpResult<Vec<String>> {
        let result = kreuzberg::plugins::list_ocr_backends()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn clear_ocr_backends() -> PhpResult<()> {
        let result = kreuzberg::plugins::clear_ocr_backends()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn list_post_processors() -> PhpResult<Vec<String>> {
        let result = kreuzberg::plugins::list_post_processors()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn get_ocr_backend_registry() -> String {
        kreuzberg::get_ocr_backend_registry()
    }

    pub fn get_document_extractor_registry() -> String {
        kreuzberg::get_document_extractor_registry()
    }

    pub fn get_post_processor_registry() -> String {
        kreuzberg::get_post_processor_registry()
    }

    pub fn get_validator_registry() -> String {
        kreuzberg::get_validator_registry()
    }

    pub fn get_renderer_registry() -> String {
        kreuzberg::get_renderer_registry()
    }

    pub fn unregister_renderer(name: String) -> PhpResult<()> {
        let result = kreuzberg::plugins::unregister_renderer(&name)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn list_renderers() -> Vec<String> {
        kreuzberg::plugins::list_renderers()
    }

    pub fn clear_renderers() -> PhpResult<()> {
        let result = kreuzberg::plugins::clear_renderers()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn validate_plugins_at_startup() -> PhpResult<String> {
        let result = kreuzberg::plugins::startup_validation::validate_plugins_at_startup()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn register_validator(validator: String) -> PhpResult<()> {
        let result = kreuzberg::plugins::register_validator(validator)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn unregister_validator(name: String) -> PhpResult<()> {
        let result = kreuzberg::plugins::unregister_validator(&name)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn list_validators() -> PhpResult<Vec<String>> {
        let result = kreuzberg::plugins::list_validators()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn clear_validators() -> PhpResult<()> {
        let result = kreuzberg::plugins::clear_validators()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn render_djot(doc: String) -> String {
        kreuzberg::rendering::render_djot(&doc)
    }

    pub fn render_html(doc: String) -> String {
        kreuzberg::rendering::render_html(&doc)
    }

    pub fn render_json(doc: String) -> String {
        kreuzberg::rendering::render_json(&doc)
    }

    pub fn render_markdown(doc: String) -> String {
        kreuzberg::rendering::render_markdown(&doc)
    }

    pub fn render_plain(doc: String) -> String {
        kreuzberg::rendering::render_plain(&doc)
    }

    pub fn sanitize_filename(path: String) -> String {
        kreuzberg::telemetry::conventions::sanitize_filename(std::path::Path::new(&path)).into()
    }

    pub fn get_metrics() -> String {
        kreuzberg::telemetry::metrics::get_metrics().into()
    }

    pub fn record_error_on_current_span(error: String) -> () {
        kreuzberg::telemetry::spans::record_error_on_current_span(&error)
    }

    pub fn record_success_on_current_span() -> () {
        kreuzberg::telemetry::spans::record_success_on_current_span()
    }

    pub fn sanitize_path(path: String) -> String {
        kreuzberg::telemetry::spans::sanitize_path(std::path::Path::new(&path))
    }

    pub fn extractor_span(extractor_name: String, mime_type: String, size_bytes: i64) -> String {
        kreuzberg::telemetry::spans::extractor_span(&extractor_name, &mime_type, size_bytes as usize)
    }

    pub fn pipeline_stage_span(stage: String) -> String {
        kreuzberg::telemetry::spans::pipeline_stage_span(&stage)
    }

    pub fn pipeline_processor_span(stage: String, processor_name: String) -> String {
        kreuzberg::telemetry::spans::pipeline_processor_span(&stage, &processor_name)
    }

    pub fn ocr_span(backend: String, language: String) -> String {
        kreuzberg::telemetry::spans::ocr_span(&backend, &language)
    }

    pub fn model_inference_span(model_name: String) -> String {
        kreuzberg::telemetry::spans::model_inference_span(&model_name)
    }

    pub fn from_utf8(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::text::utf8_validation::from_utf8(&bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn string_from_utf8(bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::text::utf8_validation::string_from_utf8(bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn is_valid_utf8(bytes: Vec<u8>) -> bool {
        kreuzberg::text::utf8_validation::is_valid_utf8(&bytes)
    }

    pub fn calculate_quality_score(text: String, metadata: Option<String>) -> f64 {
        kreuzberg::text::calculate_quality_score(&text, metadata.as_deref())
    }

    pub fn clean_extracted_text(text: String) -> String {
        kreuzberg::text::clean_extracted_text(&text)
    }

    pub fn normalize_spaces(text: String) -> String {
        kreuzberg::text::normalize_spaces(&text)
    }

    pub fn reduce_tokens(
        text: String,
        config: &TokenReductionConfig,
        language_hint: Option<String>,
    ) -> PhpResult<String> {
        let config_core: kreuzberg::TokenReductionConfig = config.clone().into();
        let result = kreuzberg::text::reduce_tokens(&text, &config_core, language_hint.as_deref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn batch_reduce_tokens(
        texts: Vec<String>,
        config: &TokenReductionConfig,
        language_hint: Option<String>,
    ) -> PhpResult<Vec<String>> {
        let texts_refs: Vec<&str> = texts.iter().map(|s| s.as_str()).collect();
        let config_core: kreuzberg::TokenReductionConfig = config.clone().into();
        let result = kreuzberg::text::batch_reduce_tokens(&texts_refs, &config_core, language_hint.as_deref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn get_reduction_statistics(original: String, reduced: String) -> String {
        kreuzberg::text::get_reduction_statistics(&original, &reduced)
    }

    pub fn bold(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::bold(start, end).into()
    }

    pub fn italic(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::italic(start, end).into()
    }

    pub fn underline(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::underline(start, end).into()
    }

    pub fn link(start: u32, end: u32, url: String, title: Option<String>) -> TextAnnotation {
        kreuzberg::builder::link(start, end, &url, title.as_deref()).into()
    }

    pub fn code(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::code(start, end).into()
    }

    pub fn strikethrough(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::strikethrough(start, end).into()
    }

    pub fn subscript(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::subscript(start, end).into()
    }

    pub fn superscript(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::superscript(start, end).into()
    }

    pub fn font_size(start: u32, end: u32, value: String) -> TextAnnotation {
        kreuzberg::builder::font_size(start, end, &value).into()
    }

    pub fn color(start: u32, end: u32, value: String) -> TextAnnotation {
        kreuzberg::builder::color(start, end, &value).into()
    }

    pub fn highlight(start: u32, end: u32) -> TextAnnotation {
        kreuzberg::builder::highlight(start, end).into()
    }

    pub fn classify_uri(url: String) -> String {
        format!("{:?}", kreuzberg::classify_uri(&url))
    }

    pub fn safe_decode(byte_data: Vec<u8>, encoding: Option<String>) -> String {
        kreuzberg::utils::safe_decode(&byte_data, encoding.as_deref())
    }

    pub fn calculate_text_confidence(text: String) -> f64 {
        kreuzberg::utils::calculate_text_confidence(&text)
    }

    pub fn fix_mojibake(text: String) -> String {
        kreuzberg::utils::fix_mojibake(&text)
    }

    pub fn snake_to_camel(val: String) -> String {
        kreuzberg::utils::snake_to_camel(val)
    }

    pub fn camel_to_snake(val: String) -> String {
        kreuzberg::utils::camel_to_snake(val)
    }

    pub fn is_markdown_header(line: String) -> bool {
        kreuzberg::utils::markdown_utils::is_markdown_header(&line)
    }

    pub fn create_string_buffer_pool(pool_size: i64, buffer_capacity: i64) -> StringBufferPool {
        StringBufferPool {
            inner: Arc::new(kreuzberg::utils::create_string_buffer_pool(
                pool_size as usize,
                buffer_capacity as usize,
            )),
        }
    }

    pub fn create_byte_buffer_pool(pool_size: i64, buffer_capacity: i64) -> ByteBufferPool {
        ByteBufferPool {
            inner: Arc::new(kreuzberg::utils::create_byte_buffer_pool(
                pool_size as usize,
                buffer_capacity as usize,
            )),
        }
    }

    pub fn estimate_pool_size(file_size: i64, mime_type: String) -> String {
        kreuzberg::utils::estimate_pool_size(file_size as u64, &mime_type)
    }

    pub fn intern_language_code(lang_code: String) -> String {
        kreuzberg::utils::string_pool::intern_language_code(&lang_code)
    }

    pub fn intern_mime_type(mime_type: String) -> String {
        kreuzberg::utils::string_pool::intern_mime_type(&mime_type)
    }

    pub fn xml_tag_name(name: Vec<u8>) -> String {
        kreuzberg::utils::xml_tag_name(&name)
    }

    pub fn escape_html_entities(text: String) -> String {
        kreuzberg::utils::escape_html_entities(&text)
    }

    pub fn detect_columns(words: Vec<String>, column_threshold: u32) -> Vec<u32> {
        let words_refs: Vec<&str> = words.iter().map(|s| s.as_str()).collect();
        kreuzberg::table_core::detect_columns(&words_refs, column_threshold)
    }

    pub fn detect_rows(words: Vec<String>, row_threshold_ratio: f64) -> Vec<u32> {
        let words_refs: Vec<&str> = words.iter().map(|s| s.as_str()).collect();
        kreuzberg::table_core::detect_rows(&words_refs, row_threshold_ratio)
    }

    pub fn reconstruct_table(words: Vec<String>, column_threshold: u32, row_threshold_ratio: f64) -> Vec<Vec<String>> {
        let words_refs: Vec<&str> = words.iter().map(|s| s.as_str()).collect();
        kreuzberg::table_core::reconstruct_table(&words_refs, column_threshold, row_threshold_ratio)
    }

    pub fn table_to_markdown(table: Vec<Vec<String>>) -> String {
        kreuzberg::table_core::table_to_markdown(&table[..])
    }

    pub fn load_server_config(config_path: Option<String>) -> PhpResult<ServerConfig> {
        let result = kreuzberg::api::load_server_config(config_path.as_deref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn openapi_json() -> String {
        kreuzberg::api::openapi::openapi_json()
    }

    pub fn create_router(config: &ExtractionConfig) -> String {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        kreuzberg::api::create_router(config_core)
    }

    pub fn create_router_with_limits(config: &ExtractionConfig, limits: String) -> String {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        kreuzberg::api::create_router_with_limits(config_core, limits)
    }

    pub fn create_router_with_limits_and_server_config(
        config: &ExtractionConfig,
        limits: String,
        server_config: &ServerConfig,
    ) -> String {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        let server_config_core: kreuzberg::ServerConfig = server_config.clone().into();
        kreuzberg::api::create_router_with_limits_and_server_config(config_core, limits, server_config_core)
    }

    pub fn serve_async(host: String, port: u16) -> PhpResult<()> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: serve_async".to_string(),
        ))
    }

    pub fn serve_with_config_async(host: String, port: u16, config: &ExtractionConfig) -> PhpResult<()> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: serve_with_config_async".to_string(),
        ))
    }

    pub fn serve_with_server_config_async(
        extraction_config: &ExtractionConfig,
        server_config: &ServerConfig,
    ) -> PhpResult<()> {
        let extraction_config_core: kreuzberg::ExtractionConfig = extraction_config.clone().into();
        let server_config_core: kreuzberg::ServerConfig = server_config.clone().into();
        WORKER_RUNTIME.block_on(async {
            let result = kreuzberg::api::serve_with_server_config(extraction_config_core, server_config_core)
                .await
                .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
            Ok(result)
        })
    }

    pub fn serve_default_async() -> PhpResult<()> {
        WORKER_RUNTIME.block_on(async {
            let result = kreuzberg::api::serve_default()
                .await
                .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
            Ok(result)
        })
    }

    pub fn map_kreuzberg_error_to_mcp(error: String) -> String {
        kreuzberg::mcp::map_kreuzberg_error_to_mcp(error)
    }

    pub fn start_mcp_server_async() -> PhpResult<()> {
        WORKER_RUNTIME.block_on(async {
            let result = kreuzberg::mcp::start_mcp_server()
                .await
                .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
            Ok(result)
        })
    }

    pub fn start_mcp_server_with_config_async(config: &ExtractionConfig) -> PhpResult<()> {
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        WORKER_RUNTIME.block_on(async {
            let result = kreuzberg::mcp::start_mcp_server_with_config(config_core)
                .await
                .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
            Ok(result)
        })
    }

    pub fn start_mcp_server_http_async(host: String, port: u16) -> PhpResult<()> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: start_mcp_server_http_async".to_string(),
        ))
    }

    pub fn start_mcp_server_http_with_config_async(
        host: String,
        port: u16,
        config: &ExtractionConfig,
    ) -> PhpResult<()> {
        Err(ext_php_rs::exception::PhpException::default(
            "Not implemented: start_mcp_server_http_with_config_async".to_string(),
        ))
    }

    pub fn detect_plain_text_boundaries(text: String) -> Vec<DetectedBoundary> {
        kreuzberg::chunking::boundary_detection::detect_plain_text_boundaries(&text)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn classify_chunk(content: String, heading_context: Option<&HeadingContext>) -> String {
        let heading_context_core: Option<kreuzberg::HeadingContext> = heading_context.map(|v| v.clone().into());
        kreuzberg::chunking::classify_chunk(&content, heading_context_core.as_ref()).into()
    }

    pub fn chunk_texts_batch(texts: Vec<String>, config: &ChunkingConfig) -> PhpResult<Vec<ChunkingResult>> {
        let texts_refs: Vec<&str> = texts.iter().map(|s| s.as_str()).collect();
        let config_core: kreuzberg::ChunkingConfig = config.clone().into();
        let result = kreuzberg::chunking::chunk_texts_batch(&texts_refs, &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn merge_segments(
        source_text: String,
        segments: Vec<String>,
        boundaries: Vec<bool>,
        max_characters: i64,
        overlap: i64,
    ) -> Vec<MergedChunk> {
        let segments_refs: Vec<&str> = segments.iter().map(|s| s.as_str()).collect();
        kreuzberg::chunking::semantic::merge::merge_segments(
            &source_text,
            &segments_refs,
            &boundaries[..],
            max_characters as usize,
            overlap as usize,
        )
        .into_iter()
        .map(Into::into)
        .collect()
    }

    pub fn precompute_utf8_boundaries(text: String) -> String {
        kreuzberg::chunking::precompute_utf8_boundaries(&text)
    }

    pub fn render_template(template: String, context: String) -> PhpResult<String> {
        let result = kreuzberg::llm::prompts::render_template(&template, &context)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn normalize(v: Vec<f32>) -> Vec<f32> {
        kreuzberg::embeddings::engine::normalize(&v[..])
    }

    pub fn get_preset(name: String) -> Option<String> {
        kreuzberg::get_preset(&name).map(Into::into)
    }

    pub fn list_presets() -> Vec<String> {
        kreuzberg::list_presets().into_iter().map(Into::into).collect()
    }

    pub fn calculate_smart_dpi(
        page_width: f64,
        page_height: f64,
        target_dpi: i32,
        max_dimension: i32,
        max_memory_mb: f64,
    ) -> i32 {
        kreuzberg::image::dpi::calculate_smart_dpi(page_width, page_height, target_dpi, max_dimension, max_memory_mb)
    }

    pub fn calculate_optimal_dpi(
        page_width: f64,
        page_height: f64,
        target_dpi: i32,
        max_dimension: i32,
        min_dpi: i32,
        max_dpi: i32,
    ) -> i32 {
        kreuzberg::image::calculate_optimal_dpi(page_width, page_height, target_dpi, max_dimension, min_dpi, max_dpi)
    }

    pub fn resize_image(image: String, new_width: u32, new_height: u32, scale_factor: f64) -> PhpResult<String> {
        let result = kreuzberg::image::resize::resize_image(&image, new_width, new_height, scale_factor)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn detect_languages(text: String, config: &LanguageDetectionConfig) -> PhpResult<Option<Vec<String>>> {
        let config_core: kreuzberg::LanguageDetectionConfig = config.clone().into();
        let result = kreuzberg::language_detection::detect_languages(&text, &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn register_language_detection_processor() -> PhpResult<()> {
        let result = kreuzberg::language_detection::register_language_detection_processor()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn get_stopwords(lang: String) -> Option<String> {
        kreuzberg::stopwords::get_stopwords(&lang).map(Into::into)
    }

    pub fn get_stopwords_with_fallback(language: String, fallback: String) -> Option<String> {
        kreuzberg::stopwords::get_stopwords_with_fallback(&language, &fallback).map(Into::into)
    }

    pub fn extract_keywords(text: String, config: &KeywordConfig) -> PhpResult<Vec<Keyword>> {
        let config_core: kreuzberg::KeywordConfig = config.clone().into();
        let result = kreuzberg::extract_keywords(&text, &config_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn text_block_to_element(block: String, page_number: i64) -> PhpResult<Option<OcrElement>> {
        let result = kreuzberg::ocr::text_block_to_element(&block, page_number as usize)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.map(Into::into))
    }

    pub fn iterator_word_to_element(
        word: String,
        block_type: Option<String>,
        para_info: Option<String>,
        page_number: i64,
    ) -> OcrElement {
        kreuzberg::ocr::conversion::iterator_word_to_element(
            &word,
            block_type,
            para_info.as_deref(),
            page_number as usize,
        )
        .into()
    }

    pub fn element_to_hocr_word(element: &OcrElement) -> String {
        let element_core: kreuzberg::OcrElement = element.clone().into();
        kreuzberg::ocr::element_to_hocr_word(&element_core)
    }

    pub fn parse_hocr_to_internal_document(hocr_html: String) -> String {
        kreuzberg::ocr::parse_hocr_to_internal_document(&hocr_html)
    }

    pub fn extract_words_from_tsv(tsv_data: String, min_confidence: f64) -> PhpResult<Vec<String>> {
        let result = kreuzberg::ocr::extract_words_from_tsv(&tsv_data, min_confidence)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn compute_hash(data: String) -> String {
        kreuzberg::ocr::compute_hash(&data)
    }

    pub fn validate_tesseract_version(version: u32) -> PhpResult<()> {
        let result = kreuzberg::ocr::validate_tesseract_version(version)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn ensure_ort_available() -> () {
        kreuzberg::ort_discovery::ensure_ort_available()
    }

    pub fn apply_execution_providers(builder: String, accel: Option<&AccelerationConfig>) -> PhpResult<String> {
        let accel_core: Option<kreuzberg::AccelerationConfig> = accel.map(|v| v.clone().into());
        let result = kreuzberg::ort_discovery::apply_execution_providers(builder, accel_core.as_ref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn is_language_supported(lang: String) -> bool {
        kreuzberg::paddle_ocr::is_language_supported(&lang)
    }

    pub fn language_to_script_family(paddle_lang: String) -> String {
        kreuzberg::paddle_ocr::language_to_script_family(&paddle_lang).into()
    }

    pub fn map_language_code(kreuzberg_code: String) -> Option<String> {
        kreuzberg::paddle_ocr::map_language_code(&kreuzberg_code).map(Into::into)
    }

    pub fn build_cell_grid(result: String, table_bbox: Option<String>) -> Vec<Vec<String>> {
        kreuzberg::layout::models::tatr::build_cell_grid(&result, table_bbox)
    }

    pub fn preprocess_imagenet(img: String, target_size: u32) -> String {
        kreuzberg::layout::preprocessing::preprocess_imagenet(&img, target_size)
    }

    pub fn preprocess_imagenet_letterbox(img: String, target_size: u32) -> String {
        kreuzberg::layout::preprocessing::preprocess_imagenet_letterbox(&img, target_size)
    }

    pub fn preprocess_rescale(img: String, target_size: u32) -> String {
        kreuzberg::layout::preprocessing::preprocess_rescale(&img, target_size)
    }

    pub fn preprocess_letterbox(img: String, target_width: u32, target_height: u32) -> String {
        kreuzberg::layout::preprocessing::preprocess_letterbox(&img, target_width, target_height)
    }

    pub fn config_from_extraction(layout_config: &LayoutDetectionConfig) -> String {
        let layout_config_core: kreuzberg::LayoutDetectionConfig = layout_config.clone().into();
        kreuzberg::layout::config_from_extraction(&layout_config_core)
    }

    pub fn take_or_create_tatr(accel: Option<&AccelerationConfig>) -> Option<String> {
        let accel_core: Option<kreuzberg::AccelerationConfig> = accel.map(|v| v.clone().into());
        kreuzberg::layout::take_or_create_tatr(accel_core.as_ref())
    }

    pub fn return_tatr(model: String) -> () {
        kreuzberg::layout::return_tatr(model)
    }

    pub fn take_or_create_slanet(variant: String, accel: Option<&AccelerationConfig>) -> Option<String> {
        let accel_core: Option<kreuzberg::AccelerationConfig> = accel.map(|v| v.clone().into());
        kreuzberg::layout::take_or_create_slanet(&variant, accel_core.as_ref())
    }

    pub fn return_slanet(variant: String, model: String) -> () {
        kreuzberg::layout::return_slanet(&variant, model)
    }

    pub fn take_or_create_table_classifier(accel: Option<&AccelerationConfig>) -> Option<String> {
        let accel_core: Option<kreuzberg::AccelerationConfig> = accel.map(|v| v.clone().into());
        kreuzberg::layout::take_or_create_table_classifier(accel_core.as_ref())
    }

    pub fn return_table_classifier(model: String) -> () {
        kreuzberg::layout::return_table_classifier(model)
    }

    pub fn extract_annotations_from_document(document: String) -> Vec<PdfAnnotation> {
        kreuzberg::pdf::extract_annotations_from_document(&document)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn extract_bookmarks(document: String) -> Vec<Uri> {
        kreuzberg::pdf::bookmarks::extract_bookmarks(&document)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn extract_embedded_files(document: String) -> Vec<EmbeddedFile> {
        kreuzberg::pdf::embedded_files::extract_embedded_files(&document)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn extract_and_process_embedded_files_async(pdf_bytes: Vec<u8>, config: &ExtractionConfig) -> String {
        String::from("[unimplemented: extract_and_process_embedded_files_async]")
    }

    pub fn initialize_font_cache() -> PhpResult<()> {
        let result = kreuzberg::pdf::initialize_font_cache()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn get_font_descriptors() -> PhpResult<Vec<String>> {
        let result = kreuzberg::pdf::get_font_descriptors()
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn cached_font_count() -> i64 {
        kreuzberg::pdf::cached_font_count() as i64
    }

    pub fn cluster_font_sizes(blocks: Vec<String>, k: i64) -> PhpResult<Vec<FontSizeCluster>> {
        let blocks_refs: Vec<&str> = blocks.iter().map(|s| s.as_str()).collect();
        let result = kreuzberg::pdf::cluster_font_sizes(&blocks_refs, k as usize)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn assign_hierarchy_levels(blocks: Vec<String>, kmeans_result: String) -> Vec<HierarchyBlock> {
        let blocks_refs: Vec<&str> = blocks.iter().map(|s| s.as_str()).collect();
        kreuzberg::pdf::assign_hierarchy_levels(&blocks_refs, &kmeans_result)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn extract_chars_with_fonts(page: String) -> PhpResult<Vec<CharData>> {
        let result = kreuzberg::pdf::extract_chars_with_fonts(&page)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn extract_segments_from_page(page: String) -> PhpResult<Vec<String>> {
        let result = kreuzberg::pdf::hierarchy::extract_segments_from_page(&page)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn should_trigger_ocr(page: String, blocks: Vec<String>, config: &ExtractionConfig) -> bool {
        let blocks_refs: Vec<&str> = blocks.iter().map(|s| s.as_str()).collect();
        let config_core: kreuzberg::ExtractionConfig = config.clone().into();
        kreuzberg::pdf::should_trigger_ocr(&page, &blocks_refs, &config_core)
    }

    pub fn extract_images_from_pdf(pdf_bytes: Vec<u8>) -> PhpResult<Vec<PdfImage>> {
        let result = kreuzberg::pdf::extract_images_from_pdf(&pdf_bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn extract_images_from_pdf_with_password(pdf_bytes: Vec<u8>, password: String) -> PhpResult<Vec<PdfImage>> {
        let result = kreuzberg::pdf::images::extract_images_from_pdf_with_password(&pdf_bytes, &password)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into_iter().map(Into::into).collect())
    }

    pub fn reextract_raw_images_via_pdfium(pdf_bytes: Vec<u8>, images: Vec<PdfImage>) -> PhpResult<u32> {
        let images_core: Vec<kreuzberg::PdfImage> = images.iter().map(|x| x.clone().into()).collect();
        let result = kreuzberg::pdf::images::reextract_raw_images_via_pdfium(&pdf_bytes, &images_core[..])
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn detect_layout_for_document(pdf_bytes: Vec<u8>, engine: String) -> PhpResult<String> {
        let result = kreuzberg::pdf::layout_runner::detect_layout_for_document(&pdf_bytes, &engine)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_metadata(pdf_bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::pdf::extract_metadata(&pdf_bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_metadata_with_password(pdf_bytes: Vec<u8>, password: Option<String>) -> PhpResult<String> {
        let result = kreuzberg::pdf::metadata::extract_metadata_with_password(&pdf_bytes, password.as_deref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_metadata_with_passwords(pdf_bytes: Vec<u8>, passwords: Vec<String>) -> PhpResult<String> {
        let passwords_refs: Vec<&str> = passwords.iter().map(|s| s.as_str()).collect();
        let result = kreuzberg::pdf::metadata::extract_metadata_with_passwords(&pdf_bytes, &passwords_refs)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_common_metadata_from_document(document: String) -> PhpResult<CommonPdfMetadata> {
        let result = kreuzberg::pdf::metadata::extract_common_metadata_from_document(&document)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result.into())
    }

    pub fn render_page_to_image(pdf_bytes: Vec<u8>, page_index: i64, options: String) -> PhpResult<String> {
        let result = kreuzberg::pdf::render_page_to_image(&pdf_bytes, page_index as usize, &options)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn render_pdf_page_to_png(
        pdf_bytes: Vec<u8>,
        page_index: i64,
        dpi: Option<i32>,
        password: Option<String>,
    ) -> PhpResult<Vec<u8>> {
        let result = kreuzberg::pdf::render_pdf_page_to_png(&pdf_bytes, page_index as usize, dpi, password.as_deref())
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_words_from_page(page: String, min_confidence: f64) -> PhpResult<Vec<String>> {
        let result = kreuzberg::pdf::extract_words_from_page(&page, min_confidence)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn segment_to_hocr_word(seg: String, page_height: f32) -> String {
        kreuzberg::pdf::table_reconstruct::segment_to_hocr_word(&seg, page_height)
    }

    pub fn split_segment_to_words(seg: String, page_height: f32) -> Vec<String> {
        kreuzberg::pdf::table_reconstruct::split_segment_to_words(&seg, page_height)
    }

    pub fn segments_to_words(segments: Vec<String>, page_height: f32) -> Vec<String> {
        let segments_refs: Vec<&str> = segments.iter().map(|s| s.as_str()).collect();
        kreuzberg::pdf::table_reconstruct::segments_to_words(&segments_refs, page_height)
    }

    pub fn post_process_table(
        table: Vec<Vec<String>>,
        layout_guided: bool,
        allow_single_column: bool,
    ) -> Option<Vec<Vec<String>>> {
        kreuzberg::pdf::table_reconstruct::post_process_table(table, layout_guided, allow_single_column)
    }

    pub fn is_well_formed_table(grid: Vec<Vec<String>>) -> bool {
        kreuzberg::pdf::table_reconstruct::is_well_formed_table(&grid[..])
    }

    pub fn extract_text_from_pdf(pdf_bytes: Vec<u8>) -> PhpResult<String> {
        let result = kreuzberg::pdf::extract_text_from_pdf(&pdf_bytes)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_text_from_pdf_with_password(pdf_bytes: Vec<u8>, password: String) -> PhpResult<String> {
        let result = kreuzberg::pdf::text::extract_text_from_pdf_with_password(&pdf_bytes, &password)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn extract_text_from_pdf_with_passwords(pdf_bytes: Vec<u8>, passwords: Vec<String>) -> PhpResult<String> {
        let passwords_refs: Vec<&str> = passwords.iter().map(|s| s.as_str()).collect();
        let result = kreuzberg::pdf::text::extract_text_from_pdf_with_passwords(&pdf_bytes, &passwords_refs)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn serialize_to_toon(result: &ExtractionResult) -> PhpResult<String> {
        let result_core: kreuzberg::ExtractionResult = result.clone().into();
        let result = kreuzberg::serialize_to_toon(&result_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }

    pub fn serialize_to_json(result: &ExtractionResult) -> PhpResult<String> {
        let result_core: kreuzberg::ExtractionResult = result.clone().into();
        let result = kreuzberg::serialize_to_json(&result_core)
            .map_err(|e| ext_php_rs::exception::PhpException::default(e.to_string()))?;
        Ok(result)
    }
}

impl From<AccelerationConfig> for kreuzberg::AccelerationConfig {
    fn from(val: AccelerationConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::AccelerationConfig> for AccelerationConfig {
    fn from(val: kreuzberg::AccelerationConfig) -> Self {
        Self {
            provider: serde_json::to_value(val.provider)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            device_id: val.device_id,
        }
    }
}

impl From<ContentFilterConfig> for kreuzberg::ContentFilterConfig {
    fn from(val: ContentFilterConfig) -> Self {
        Self {
            include_headers: val.include_headers,
            include_footers: val.include_footers,
            strip_repeating_text: val.strip_repeating_text,
            include_watermarks: val.include_watermarks,
        }
    }
}

impl From<kreuzberg::ContentFilterConfig> for ContentFilterConfig {
    fn from(val: kreuzberg::ContentFilterConfig) -> Self {
        Self {
            include_headers: val.include_headers,
            include_footers: val.include_footers,
            strip_repeating_text: val.strip_repeating_text,
            include_watermarks: val.include_watermarks,
        }
    }
}

impl From<EmailConfig> for kreuzberg::EmailConfig {
    fn from(val: EmailConfig) -> Self {
        Self {
            msg_fallback_codepage: val.msg_fallback_codepage,
        }
    }
}

impl From<kreuzberg::EmailConfig> for EmailConfig {
    fn from(val: kreuzberg::EmailConfig) -> Self {
        Self {
            msg_fallback_codepage: val.msg_fallback_codepage,
        }
    }
}

impl From<ExtractionConfig> for kreuzberg::ExtractionConfig {
    fn from(val: ExtractionConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::ExtractionConfig> for ExtractionConfig {
    fn from(val: kreuzberg::ExtractionConfig) -> Self {
        Self {
            use_cache: val.use_cache,
            enable_quality_processing: val.enable_quality_processing,
            ocr: val.ocr.map(Into::into),
            force_ocr: val.force_ocr,
            force_ocr_pages: val
                .force_ocr_pages
                .as_ref()
                .map(|v| v.iter().map(|&x| x as i64).collect()),
            disable_ocr: val.disable_ocr,
            chunking: val.chunking.map(Into::into),
            content_filter: val.content_filter.map(Into::into),
            images: val.images.map(Into::into),
            pdf_options: val.pdf_options.map(Into::into),
            token_reduction: val.token_reduction.map(Into::into),
            language_detection: val.language_detection.map(Into::into),
            pages: val.pages.map(Into::into),
            postprocessor: val.postprocessor.map(Into::into),
            html_options: val.html_options.as_ref().map(|v| format!("{v:?}")),
            html_output: val.html_output.map(Into::into),
            extraction_timeout_secs: val.extraction_timeout_secs.map(|v| v as i64),
            max_concurrent_extractions: val.max_concurrent_extractions.map(|v| v as i64),
            result_format: format!("{:?}", val.result_format),
            security_limits: val.security_limits.as_ref().map(|v| format!("{v:?}")),
            output_format: format!("{:?}", val.output_format),
            layout: val.layout.map(Into::into),
            include_document_structure: val.include_document_structure,
            acceleration: val.acceleration.map(Into::into),
            cache_namespace: val.cache_namespace,
            cache_ttl_secs: val.cache_ttl_secs.map(|v| v as i64),
            email: val.email.map(Into::into),
            concurrency: val.concurrency.as_ref().map(|v| format!("{v:?}")),
            max_archive_depth: val.max_archive_depth as i64,
            tree_sitter: val.tree_sitter.map(Into::into),
            structured_extraction: val.structured_extraction.map(Into::into),
            cancel_token: val.cancel_token.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<FileExtractionConfig> for kreuzberg::FileExtractionConfig {
    fn from(val: FileExtractionConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::FileExtractionConfig> for FileExtractionConfig {
    fn from(val: kreuzberg::FileExtractionConfig) -> Self {
        Self {
            enable_quality_processing: val.enable_quality_processing,
            ocr: val.ocr.map(Into::into),
            force_ocr: val.force_ocr,
            force_ocr_pages: val
                .force_ocr_pages
                .as_ref()
                .map(|v| v.iter().map(|&x| x as i64).collect()),
            disable_ocr: val.disable_ocr,
            chunking: val.chunking.map(Into::into),
            content_filter: val.content_filter.map(Into::into),
            images: val.images.map(Into::into),
            pdf_options: val.pdf_options.map(Into::into),
            token_reduction: val.token_reduction.map(Into::into),
            language_detection: val.language_detection.map(Into::into),
            pages: val.pages.map(Into::into),
            postprocessor: val.postprocessor.map(Into::into),
            html_options: val.html_options.as_ref().map(|v| format!("{v:?}")),
            result_format: val.result_format.as_ref().map(|v| format!("{v:?}")),
            output_format: val.output_format.as_ref().map(|v| format!("{v:?}")),
            include_document_structure: val.include_document_structure,
            layout: val.layout.map(Into::into),
            timeout_secs: val.timeout_secs.map(|v| v as i64),
            tree_sitter: val.tree_sitter.map(Into::into),
            structured_extraction: val.structured_extraction.map(Into::into),
        }
    }
}

impl From<ImageExtractionConfig> for kreuzberg::ImageExtractionConfig {
    fn from(val: ImageExtractionConfig) -> Self {
        Self {
            extract_images: val.extract_images,
            target_dpi: val.target_dpi,
            max_image_dimension: val.max_image_dimension,
            inject_placeholders: val.inject_placeholders,
            auto_adjust_dpi: val.auto_adjust_dpi,
            min_dpi: val.min_dpi,
            max_dpi: val.max_dpi,
        }
    }
}

impl From<kreuzberg::ImageExtractionConfig> for ImageExtractionConfig {
    fn from(val: kreuzberg::ImageExtractionConfig) -> Self {
        Self {
            extract_images: val.extract_images,
            target_dpi: val.target_dpi,
            max_image_dimension: val.max_image_dimension,
            inject_placeholders: val.inject_placeholders,
            auto_adjust_dpi: val.auto_adjust_dpi,
            min_dpi: val.min_dpi,
            max_dpi: val.max_dpi,
        }
    }
}

impl From<TokenReductionOptions> for kreuzberg::TokenReductionOptions {
    fn from(val: TokenReductionOptions) -> Self {
        Self {
            mode: val.mode,
            preserve_important_words: val.preserve_important_words,
        }
    }
}

impl From<kreuzberg::TokenReductionOptions> for TokenReductionOptions {
    fn from(val: kreuzberg::TokenReductionOptions) -> Self {
        Self {
            mode: val.mode,
            preserve_important_words: val.preserve_important_words,
        }
    }
}

impl From<LanguageDetectionConfig> for kreuzberg::LanguageDetectionConfig {
    fn from(val: LanguageDetectionConfig) -> Self {
        Self {
            enabled: val.enabled,
            min_confidence: val.min_confidence,
            detect_multiple: val.detect_multiple,
        }
    }
}

impl From<kreuzberg::LanguageDetectionConfig> for LanguageDetectionConfig {
    fn from(val: kreuzberg::LanguageDetectionConfig) -> Self {
        Self {
            enabled: val.enabled,
            min_confidence: val.min_confidence,
            detect_multiple: val.detect_multiple,
        }
    }
}

impl From<HtmlOutputConfig> for kreuzberg::HtmlOutputConfig {
    fn from(val: HtmlOutputConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::HtmlOutputConfig> for HtmlOutputConfig {
    fn from(val: kreuzberg::HtmlOutputConfig) -> Self {
        Self {
            css: val.css,
            css_file: val.css_file.map(|p| p.to_string_lossy().to_string()),
            theme: serde_json::to_value(val.theme)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            class_prefix: val.class_prefix,
            embed_css: val.embed_css,
        }
    }
}

impl From<LayoutDetectionConfig> for kreuzberg::LayoutDetectionConfig {
    fn from(val: LayoutDetectionConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::LayoutDetectionConfig> for LayoutDetectionConfig {
    fn from(val: kreuzberg::LayoutDetectionConfig) -> Self {
        Self {
            confidence_threshold: val.confidence_threshold,
            apply_heuristics: val.apply_heuristics,
            table_model: serde_json::to_value(val.table_model)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            acceleration: val.acceleration.map(Into::into),
        }
    }
}

impl From<LlmConfig> for kreuzberg::LlmConfig {
    fn from(val: LlmConfig) -> Self {
        Self {
            model: val.model,
            api_key: val.api_key,
            base_url: val.base_url,
            timeout_secs: val.timeout_secs.map(|v| v as u64),
            max_retries: val.max_retries,
            temperature: val.temperature,
            max_tokens: val.max_tokens.map(|v| v as u64),
        }
    }
}

impl From<kreuzberg::LlmConfig> for LlmConfig {
    fn from(val: kreuzberg::LlmConfig) -> Self {
        Self {
            model: val.model,
            api_key: val.api_key,
            base_url: val.base_url,
            timeout_secs: val.timeout_secs.map(|v| v as i64),
            max_retries: val.max_retries,
            temperature: val.temperature,
            max_tokens: val.max_tokens.map(|v| v as i64),
        }
    }
}

impl From<StructuredExtractionConfig> for kreuzberg::StructuredExtractionConfig {
    fn from(val: StructuredExtractionConfig) -> Self {
        Self {
            schema: Default::default(),
            schema_name: val.schema_name,
            schema_description: val.schema_description,
            strict: val.strict,
            prompt: val.prompt,
            llm: val.llm.into(),
        }
    }
}

impl From<kreuzberg::StructuredExtractionConfig> for StructuredExtractionConfig {
    fn from(val: kreuzberg::StructuredExtractionConfig) -> Self {
        Self {
            schema: val.schema.to_string(),
            schema_name: val.schema_name,
            schema_description: val.schema_description,
            strict: val.strict,
            prompt: val.prompt,
            llm: val.llm.into(),
        }
    }
}

impl From<OcrQualityThresholds> for kreuzberg::OcrQualityThresholds {
    fn from(val: OcrQualityThresholds) -> Self {
        Self {
            min_total_non_whitespace: val.min_total_non_whitespace as usize,
            min_non_whitespace_per_page: val.min_non_whitespace_per_page,
            min_meaningful_word_len: val.min_meaningful_word_len as usize,
            min_meaningful_words: val.min_meaningful_words as usize,
            min_alnum_ratio: val.min_alnum_ratio,
            min_garbage_chars: val.min_garbage_chars as usize,
            max_fragmented_word_ratio: val.max_fragmented_word_ratio,
            critical_fragmented_word_ratio: val.critical_fragmented_word_ratio,
            min_avg_word_length: val.min_avg_word_length,
            min_words_for_avg_length_check: val.min_words_for_avg_length_check as usize,
            min_consecutive_repeat_ratio: val.min_consecutive_repeat_ratio,
            min_words_for_repeat_check: val.min_words_for_repeat_check as usize,
            substantive_min_chars: val.substantive_min_chars as usize,
            non_text_min_chars: val.non_text_min_chars as usize,
            alnum_ws_ratio_threshold: val.alnum_ws_ratio_threshold,
            pipeline_min_quality: val.pipeline_min_quality,
        }
    }
}

impl From<kreuzberg::OcrQualityThresholds> for OcrQualityThresholds {
    fn from(val: kreuzberg::OcrQualityThresholds) -> Self {
        Self {
            min_total_non_whitespace: val.min_total_non_whitespace as i64,
            min_non_whitespace_per_page: val.min_non_whitespace_per_page,
            min_meaningful_word_len: val.min_meaningful_word_len as i64,
            min_meaningful_words: val.min_meaningful_words as i64,
            min_alnum_ratio: val.min_alnum_ratio,
            min_garbage_chars: val.min_garbage_chars as i64,
            max_fragmented_word_ratio: val.max_fragmented_word_ratio,
            critical_fragmented_word_ratio: val.critical_fragmented_word_ratio,
            min_avg_word_length: val.min_avg_word_length,
            min_words_for_avg_length_check: val.min_words_for_avg_length_check as i64,
            min_consecutive_repeat_ratio: val.min_consecutive_repeat_ratio,
            min_words_for_repeat_check: val.min_words_for_repeat_check as i64,
            substantive_min_chars: val.substantive_min_chars as i64,
            non_text_min_chars: val.non_text_min_chars as i64,
            alnum_ws_ratio_threshold: val.alnum_ws_ratio_threshold,
            pipeline_min_quality: val.pipeline_min_quality,
        }
    }
}

impl From<OcrPipelineStage> for kreuzberg::OcrPipelineStage {
    fn from(val: OcrPipelineStage) -> Self {
        Self {
            backend: val.backend,
            priority: val.priority,
            language: val.language,
            tesseract_config: val.tesseract_config.map(Into::into),
            paddle_ocr_config: Default::default(),
            vlm_config: val.vlm_config.map(Into::into),
        }
    }
}

impl From<kreuzberg::OcrPipelineStage> for OcrPipelineStage {
    fn from(val: kreuzberg::OcrPipelineStage) -> Self {
        Self {
            backend: val.backend,
            priority: val.priority,
            language: val.language,
            tesseract_config: val.tesseract_config.map(Into::into),
            paddle_ocr_config: val.paddle_ocr_config.as_ref().map(ToString::to_string),
            vlm_config: val.vlm_config.map(Into::into),
        }
    }
}

impl From<OcrPipelineConfig> for kreuzberg::OcrPipelineConfig {
    fn from(val: OcrPipelineConfig) -> Self {
        Self {
            stages: val.stages.into_iter().map(Into::into).collect(),
            quality_thresholds: val.quality_thresholds.into(),
        }
    }
}

impl From<kreuzberg::OcrPipelineConfig> for OcrPipelineConfig {
    fn from(val: kreuzberg::OcrPipelineConfig) -> Self {
        Self {
            stages: val.stages.into_iter().map(Into::into).collect(),
            quality_thresholds: val.quality_thresholds.into(),
        }
    }
}

impl From<OcrConfig> for kreuzberg::OcrConfig {
    fn from(val: OcrConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::OcrConfig> for OcrConfig {
    fn from(val: kreuzberg::OcrConfig) -> Self {
        Self {
            enabled: val.enabled,
            backend: val.backend,
            language: val.language,
            tesseract_config: val.tesseract_config.map(Into::into),
            output_format: val.output_format.as_ref().map(|v| format!("{v:?}")),
            paddle_ocr_config: val.paddle_ocr_config.as_ref().map(ToString::to_string),
            element_config: val.element_config.map(Into::into),
            quality_thresholds: val.quality_thresholds.map(Into::into),
            pipeline: val.pipeline.map(Into::into),
            auto_rotate: val.auto_rotate,
            vlm_config: val.vlm_config.map(Into::into),
            vlm_prompt: val.vlm_prompt,
        }
    }
}

impl From<PageConfig> for kreuzberg::PageConfig {
    fn from(val: PageConfig) -> Self {
        Self {
            extract_pages: val.extract_pages,
            insert_page_markers: val.insert_page_markers,
            marker_format: val.marker_format,
        }
    }
}

impl From<kreuzberg::PageConfig> for PageConfig {
    fn from(val: kreuzberg::PageConfig) -> Self {
        Self {
            extract_pages: val.extract_pages,
            insert_page_markers: val.insert_page_markers,
            marker_format: val.marker_format,
        }
    }
}

impl From<PdfConfig> for kreuzberg::PdfConfig {
    fn from(val: PdfConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::PdfConfig> for PdfConfig {
    fn from(val: kreuzberg::PdfConfig) -> Self {
        Self {
            backend: serde_json::to_value(val.backend)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            extract_images: val.extract_images,
            passwords: val.passwords,
            extract_metadata: val.extract_metadata,
            hierarchy: val.hierarchy.map(Into::into),
            extract_annotations: val.extract_annotations,
            top_margin_fraction: val.top_margin_fraction,
            bottom_margin_fraction: val.bottom_margin_fraction,
            allow_single_column_tables: val.allow_single_column_tables,
        }
    }
}

impl From<HierarchyConfig> for kreuzberg::HierarchyConfig {
    fn from(val: HierarchyConfig) -> Self {
        Self {
            enabled: val.enabled,
            k_clusters: val.k_clusters as usize,
            include_bbox: val.include_bbox,
            ocr_coverage_threshold: val.ocr_coverage_threshold,
        }
    }
}

impl From<kreuzberg::HierarchyConfig> for HierarchyConfig {
    fn from(val: kreuzberg::HierarchyConfig) -> Self {
        Self {
            enabled: val.enabled,
            k_clusters: val.k_clusters as i64,
            include_bbox: val.include_bbox,
            ocr_coverage_threshold: val.ocr_coverage_threshold,
        }
    }
}

impl From<PostProcessorConfig> for kreuzberg::PostProcessorConfig {
    fn from(val: PostProcessorConfig) -> Self {
        Self {
            enabled: val.enabled,
            enabled_processors: val.enabled_processors,
            disabled_processors: val.disabled_processors,
            enabled_set: Default::default(),
            disabled_set: Default::default(),
        }
    }
}

impl From<kreuzberg::PostProcessorConfig> for PostProcessorConfig {
    fn from(val: kreuzberg::PostProcessorConfig) -> Self {
        Self {
            enabled: val.enabled,
            enabled_processors: val.enabled_processors,
            disabled_processors: val.disabled_processors,
            enabled_set: val.enabled_set.as_ref().map(|v| format!("{v:?}")),
            disabled_set: val.disabled_set.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<ChunkingConfig> for kreuzberg::ChunkingConfig {
    fn from(val: ChunkingConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::ChunkingConfig> for ChunkingConfig {
    fn from(val: kreuzberg::ChunkingConfig) -> Self {
        Self {
            max_characters: val.max_characters as i64,
            overlap: val.overlap as i64,
            trim: val.trim,
            chunker_type: serde_json::to_value(val.chunker_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            embedding: val.embedding.map(Into::into),
            preset: val.preset,
            sizing: serde_json::to_value(val.sizing)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            prepend_heading_context: val.prepend_heading_context,
            topic_threshold: val.topic_threshold,
        }
    }
}

impl From<EmbeddingConfig> for kreuzberg::EmbeddingConfig {
    fn from(val: EmbeddingConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::EmbeddingConfig> for EmbeddingConfig {
    fn from(val: kreuzberg::EmbeddingConfig) -> Self {
        Self {
            model: serde_json::to_value(val.model)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            normalize: val.normalize,
            batch_size: val.batch_size as i64,
            show_download_progress: val.show_download_progress,
            cache_dir: val.cache_dir.map(|p| p.to_string_lossy().to_string()),
            acceleration: val.acceleration.map(Into::into),
        }
    }
}

impl From<TreeSitterConfig> for kreuzberg::TreeSitterConfig {
    fn from(val: TreeSitterConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::TreeSitterConfig> for TreeSitterConfig {
    fn from(val: kreuzberg::TreeSitterConfig) -> Self {
        Self {
            enabled: val.enabled,
            cache_dir: val.cache_dir.map(|p| p.to_string_lossy().to_string()),
            languages: val.languages,
            groups: val.groups,
            process: val.process.into(),
        }
    }
}

impl From<TreeSitterProcessConfig> for kreuzberg::TreeSitterProcessConfig {
    fn from(val: TreeSitterProcessConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::TreeSitterProcessConfig> for TreeSitterProcessConfig {
    fn from(val: kreuzberg::TreeSitterProcessConfig) -> Self {
        Self {
            structure: val.structure,
            imports: val.imports,
            exports: val.exports,
            comments: val.comments,
            docstrings: val.docstrings,
            symbols: val.symbols,
            diagnostics: val.diagnostics,
            chunk_max_size: val.chunk_max_size.map(|v| v as i64),
            content_mode: serde_json::to_value(val.content_mode)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
        }
    }
}

impl From<SupportedFormat> for kreuzberg::SupportedFormat {
    fn from(val: SupportedFormat) -> Self {
        Self {
            extension: val.extension,
            mime_type: val.mime_type,
        }
    }
}

impl From<kreuzberg::SupportedFormat> for SupportedFormat {
    fn from(val: kreuzberg::SupportedFormat) -> Self {
        Self {
            extension: val.extension,
            mime_type: val.mime_type,
        }
    }
}

impl From<ServerConfig> for kreuzberg::ServerConfig {
    fn from(val: ServerConfig) -> Self {
        Self {
            host: val.host,
            port: val.port,
            cors_origins: val.cors_origins,
            max_request_body_bytes: val.max_request_body_bytes as usize,
            max_multipart_field_bytes: val.max_multipart_field_bytes as usize,
        }
    }
}

impl From<kreuzberg::ServerConfig> for ServerConfig {
    fn from(val: kreuzberg::ServerConfig) -> Self {
        Self {
            host: val.host,
            port: val.port,
            cors_origins: val.cors_origins,
            max_request_body_bytes: val.max_request_body_bytes as i64,
            max_multipart_field_bytes: val.max_multipart_field_bytes as i64,
        }
    }
}

impl From<StructuredDataResult> for kreuzberg::extraction::StructuredDataResult {
    fn from(val: StructuredDataResult) -> Self {
        Self {
            content: val.content,
            format: Default::default(),
            metadata: val.metadata.into_iter().collect(),
            text_fields: val.text_fields,
        }
    }
}

impl From<kreuzberg::extraction::StructuredDataResult> for StructuredDataResult {
    fn from(val: kreuzberg::extraction::StructuredDataResult) -> Self {
        Self {
            content: val.content,
            format: format!("{:?}", val.format),
            metadata: val.metadata.into_iter().collect(),
            text_fields: val.text_fields,
        }
    }
}

impl From<ImageOcrResult> for kreuzberg::extraction::image::ImageOcrResult {
    fn from(val: ImageOcrResult) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::extraction::image::ImageOcrResult> for ImageOcrResult {
    fn from(val: kreuzberg::extraction::image::ImageOcrResult) -> Self {
        Self {
            content: val.content,
            boundaries: val.boundaries.map(|v| v.into_iter().map(Into::into).collect()),
            page_contents: val.page_contents.map(|v| v.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<kreuzberg::extraction::html::HtmlExtractionResult> for HtmlExtractionResult {
    fn from(val: kreuzberg::extraction::html::HtmlExtractionResult) -> Self {
        Self {
            markdown: val.markdown,
            images: val.images.into_iter().map(Into::into).collect(),
            warnings: val.warnings,
        }
    }
}

impl From<kreuzberg::extraction::html::ExtractedInlineImage> for ExtractedInlineImage {
    fn from(val: kreuzberg::extraction::html::ExtractedInlineImage) -> Self {
        Self {
            data: val.data.to_vec(),
            format: val.format,
            filename: val.filename,
            description: val.description,
            dimensions: val.dimensions.as_ref().map(|v| format!("{v:?}")),
            attributes: val.attributes.iter().map(|i| format!("{:?}", i)).collect(),
        }
    }
}

impl From<kreuzberg::extraction::docx::drawing::Drawing> for Drawing {
    fn from(val: kreuzberg::extraction::docx::drawing::Drawing) -> Self {
        Self {
            drawing_type: format!("{:?}", val.drawing_type),
            extent: val.extent.as_ref().map(|v| format!("{v:?}")),
            doc_properties: val.doc_properties.as_ref().map(|v| format!("{v:?}")),
            image_ref: val.image_ref,
        }
    }
}

impl From<kreuzberg::extraction::docx::drawing::AnchorProperties> for AnchorProperties {
    fn from(val: kreuzberg::extraction::docx::drawing::AnchorProperties) -> Self {
        Self {
            behind_doc: val.behind_doc,
            layout_in_cell: val.layout_in_cell,
            relative_height: val.relative_height,
            position_h: val.position_h.as_ref().map(|v| format!("{v:?}")),
            position_v: val.position_v.as_ref().map(|v| format!("{v:?}")),
            wrap_type: format!("{:?}", val.wrap_type),
        }
    }
}

impl From<kreuzberg::extraction::docx::parser::HeaderFooter> for HeaderFooter {
    fn from(val: kreuzberg::extraction::docx::parser::HeaderFooter) -> Self {
        Self {
            paragraphs: val.paragraphs.iter().map(|i| format!("{:?}", i)).collect(),
            tables: val.tables.iter().map(|i| format!("{:?}", i)).collect(),
            header_type: format!("{:?}", val.header_type),
        }
    }
}

impl From<kreuzberg::extraction::docx::parser::Note> for Note {
    fn from(val: kreuzberg::extraction::docx::parser::Note) -> Self {
        Self {
            id: val.id,
            note_type: format!("{:?}", val.note_type),
            paragraphs: val.paragraphs.iter().map(|i| format!("{:?}", i)).collect(),
        }
    }
}

impl From<kreuzberg::extraction::docx::section::PageMarginsPoints> for PageMarginsPoints {
    fn from(val: kreuzberg::extraction::docx::section::PageMarginsPoints) -> Self {
        Self {
            top: val.top,
            right: val.right,
            bottom: val.bottom,
            left: val.left,
            header: val.header,
            footer: val.footer,
            gutter: val.gutter,
        }
    }
}

impl From<kreuzberg::extraction::docx::styles::StyleDefinition> for StyleDefinition {
    fn from(val: kreuzberg::extraction::docx::styles::StyleDefinition) -> Self {
        Self {
            id: val.id,
            name: val.name,
            style_type: format!("{:?}", val.style_type),
            based_on: val.based_on,
            next_style: val.next_style,
            is_default: val.is_default,
            paragraph_properties: format!("{:?}", val.paragraph_properties),
            run_properties: format!("{:?}", val.run_properties),
        }
    }
}

impl From<kreuzberg::extraction::docx::styles::ResolvedStyle> for ResolvedStyle {
    fn from(val: kreuzberg::extraction::docx::styles::ResolvedStyle) -> Self {
        Self {
            paragraph_properties: format!("{:?}", val.paragraph_properties),
            run_properties: format!("{:?}", val.run_properties),
        }
    }
}

impl From<kreuzberg::extraction::docx::table::TableProperties> for TableProperties {
    fn from(val: kreuzberg::extraction::docx::table::TableProperties) -> Self {
        Self {
            style_id: val.style_id,
            width: val.width.as_ref().map(|v| format!("{v:?}")),
            alignment: val.alignment,
            layout: val.layout,
            look: val.look.as_ref().map(|v| format!("{v:?}")),
            borders: val.borders.as_ref().map(|v| format!("{v:?}")),
            cell_margins: val.cell_margins.as_ref().map(|v| format!("{v:?}")),
            indent: val.indent.as_ref().map(|v| format!("{v:?}")),
            caption: val.caption,
        }
    }
}

impl From<kreuzberg::extraction::XlsxAppProperties> for XlsxAppProperties {
    fn from(val: kreuzberg::extraction::XlsxAppProperties) -> Self {
        Self {
            application: val.application,
            app_version: val.app_version,
            doc_security: val.doc_security,
            scale_crop: val.scale_crop,
            links_up_to_date: val.links_up_to_date,
            shared_doc: val.shared_doc,
            hyperlinks_changed: val.hyperlinks_changed,
            company: val.company,
            worksheet_names: val.worksheet_names,
        }
    }
}

impl From<kreuzberg::extraction::PptxAppProperties> for PptxAppProperties {
    fn from(val: kreuzberg::extraction::PptxAppProperties) -> Self {
        Self {
            application: val.application,
            app_version: val.app_version,
            total_time: val.total_time,
            company: val.company,
            doc_security: val.doc_security,
            scale_crop: val.scale_crop,
            links_up_to_date: val.links_up_to_date,
            shared_doc: val.shared_doc,
            hyperlinks_changed: val.hyperlinks_changed,
            slides: val.slides,
            notes: val.notes,
            hidden_slides: val.hidden_slides,
            multimedia_clips: val.multimedia_clips,
            presentation_format: val.presentation_format,
            slide_titles: val.slide_titles,
        }
    }
}

impl From<kreuzberg::extraction::OdtProperties> for OdtProperties {
    fn from(val: kreuzberg::extraction::OdtProperties) -> Self {
        Self {
            title: val.title,
            subject: val.subject,
            creator: val.creator,
            initial_creator: val.initial_creator,
            keywords: val.keywords,
            description: val.description,
            date: val.date,
            creation_date: val.creation_date,
            language: val.language,
            generator: val.generator,
            editing_duration: val.editing_duration,
            editing_cycles: val.editing_cycles,
            page_count: val.page_count,
            word_count: val.word_count,
            character_count: val.character_count,
            paragraph_count: val.paragraph_count,
            table_count: val.table_count,
            image_count: val.image_count,
        }
    }
}

impl From<OcrFallbackDecision> for kreuzberg::extractors::pdf::OcrFallbackDecision {
    fn from(val: OcrFallbackDecision) -> Self {
        Self {
            stats: Default::default(),
            avg_non_whitespace: val.avg_non_whitespace,
            avg_alnum: val.avg_alnum,
            fallback: val.fallback,
        }
    }
}

impl From<kreuzberg::extractors::pdf::OcrFallbackDecision> for OcrFallbackDecision {
    fn from(val: kreuzberg::extractors::pdf::OcrFallbackDecision) -> Self {
        Self {
            stats: format!("{:?}", val.stats),
            avg_non_whitespace: val.avg_non_whitespace,
            avg_alnum: val.avg_alnum,
            fallback: val.fallback,
        }
    }
}

impl From<TokenReductionConfig> for kreuzberg::TokenReductionConfig {
    fn from(val: TokenReductionConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::TokenReductionConfig> for TokenReductionConfig {
    fn from(val: kreuzberg::TokenReductionConfig) -> Self {
        Self {
            level: serde_json::to_value(val.level)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            language_hint: val.language_hint,
            preserve_markdown: val.preserve_markdown,
            preserve_code: val.preserve_code,
            semantic_threshold: val.semantic_threshold,
            enable_parallel: val.enable_parallel,
            use_simd: val.use_simd,
            custom_stopwords: val.custom_stopwords.map(|m| m.into_iter().collect()),
            preserve_patterns: val.preserve_patterns,
            target_reduction: val.target_reduction,
            enable_semantic_clustering: val.enable_semantic_clustering,
        }
    }
}

impl From<PdfAnnotation> for kreuzberg::PdfAnnotation {
    fn from(val: PdfAnnotation) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::PdfAnnotation> for PdfAnnotation {
    fn from(val: kreuzberg::PdfAnnotation) -> Self {
        Self {
            annotation_type: serde_json::to_value(val.annotation_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            content: val.content,
            page_number: val.page_number as i64,
            bounding_box: val.bounding_box.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<DjotContent> for kreuzberg::DjotContent {
    fn from(val: DjotContent) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::DjotContent> for DjotContent {
    fn from(val: kreuzberg::DjotContent) -> Self {
        Self {
            plain_text: val.plain_text,
            blocks: val.blocks.into_iter().map(Into::into).collect(),
            metadata: val.metadata.into(),
            tables: val.tables.iter().map(|i| format!("{:?}", i)).collect(),
            images: val.images.into_iter().map(Into::into).collect(),
            links: val.links.into_iter().map(Into::into).collect(),
            footnotes: val.footnotes.into_iter().map(Into::into).collect(),
            attributes: val.attributes.iter().map(|i| format!("{:?}", i)).collect(),
        }
    }
}

impl From<FormattedBlock> for kreuzberg::FormattedBlock {
    fn from(val: FormattedBlock) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::FormattedBlock> for FormattedBlock {
    fn from(val: kreuzberg::FormattedBlock) -> Self {
        Self {
            block_type: serde_json::to_value(val.block_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            level: val.level.map(|v| v as i64),
            inline_content: val.inline_content.into_iter().map(Into::into).collect(),
            attributes: val.attributes.as_ref().map(|v| format!("{v:?}")),
            language: val.language,
            code: val.code,
            children: val.children.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<InlineElement> for kreuzberg::InlineElement {
    fn from(val: InlineElement) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::InlineElement> for InlineElement {
    fn from(val: kreuzberg::InlineElement) -> Self {
        Self {
            element_type: serde_json::to_value(val.element_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            content: val.content,
            attributes: val.attributes.as_ref().map(|v| format!("{v:?}")),
            metadata: val.metadata.map(|m| m.into_iter().collect()),
        }
    }
}

impl From<DjotImage> for kreuzberg::DjotImage {
    fn from(val: DjotImage) -> Self {
        Self {
            src: val.src,
            alt: val.alt,
            title: val.title,
            attributes: Default::default(),
        }
    }
}

impl From<kreuzberg::DjotImage> for DjotImage {
    fn from(val: kreuzberg::DjotImage) -> Self {
        Self {
            src: val.src,
            alt: val.alt,
            title: val.title,
            attributes: val.attributes.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<DjotLink> for kreuzberg::DjotLink {
    fn from(val: DjotLink) -> Self {
        Self {
            url: val.url,
            text: val.text,
            title: val.title,
            attributes: Default::default(),
        }
    }
}

impl From<kreuzberg::DjotLink> for DjotLink {
    fn from(val: kreuzberg::DjotLink) -> Self {
        Self {
            url: val.url,
            text: val.text,
            title: val.title,
            attributes: val.attributes.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<Footnote> for kreuzberg::Footnote {
    fn from(val: Footnote) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::Footnote> for Footnote {
    fn from(val: kreuzberg::Footnote) -> Self {
        Self {
            label: val.label,
            content: val.content.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<DocumentStructure> for kreuzberg::DocumentStructure {
    fn from(val: DocumentStructure) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::DocumentStructure> for DocumentStructure {
    fn from(val: kreuzberg::DocumentStructure) -> Self {
        Self {
            nodes: val.nodes.into_iter().map(Into::into).collect(),
            source_format: val.source_format,
            relationships: val.relationships.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<DocumentRelationship> for kreuzberg::DocumentRelationship {
    fn from(val: DocumentRelationship) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::DocumentRelationship> for DocumentRelationship {
    fn from(val: kreuzberg::DocumentRelationship) -> Self {
        Self {
            source: val.source.0,
            target: val.target.0,
            kind: serde_json::to_value(val.kind)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
        }
    }
}

impl From<DocumentNode> for kreuzberg::DocumentNode {
    fn from(val: DocumentNode) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::DocumentNode> for DocumentNode {
    fn from(val: kreuzberg::DocumentNode) -> Self {
        Self {
            id: format!("{:?}", val.id),
            content: serde_json::to_value(val.content)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            parent: val.parent.map(|v| v.0),
            children: val.children.iter().map(|v| v.0).collect::<Vec<_>>(),
            content_layer: serde_json::to_value(val.content_layer)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            page: val.page,
            page_end: val.page_end,
            bbox: val.bbox.as_ref().map(|v| format!("{v:?}")),
            annotations: val.annotations.into_iter().map(Into::into).collect(),
            attributes: val.attributes.map(|m| m.into_iter().collect()),
        }
    }
}

impl From<kreuzberg::GridCell> for GridCell {
    fn from(val: kreuzberg::GridCell) -> Self {
        Self {
            content: val.content,
            row: val.row,
            col: val.col,
            row_span: val.row_span,
            col_span: val.col_span,
            is_header: val.is_header,
            bbox: val.bbox.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<TextAnnotation> for kreuzberg::TextAnnotation {
    fn from(val: TextAnnotation) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::TextAnnotation> for TextAnnotation {
    fn from(val: kreuzberg::TextAnnotation) -> Self {
        Self {
            start: val.start,
            end: val.end,
            kind: serde_json::to_value(val.kind)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
        }
    }
}

impl From<ExtractionResult> for kreuzberg::ExtractionResult {
    fn from(val: ExtractionResult) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::ExtractionResult> for ExtractionResult {
    fn from(val: kreuzberg::ExtractionResult) -> Self {
        Self {
            content: val.content,
            mime_type: format!("{:?}", val.mime_type),
            metadata: val.metadata.into(),
            tables: val.tables.iter().map(|i| format!("{:?}", i)).collect(),
            detected_languages: val.detected_languages,
            chunks: val.chunks.map(|v| v.into_iter().map(Into::into).collect()),
            images: val.images.map(|v| v.into_iter().map(Into::into).collect()),
            pages: val.pages.map(|v| v.into_iter().map(Into::into).collect()),
            elements: val.elements.map(|v| v.into_iter().map(Into::into).collect()),
            djot_content: val.djot_content.map(Into::into),
            ocr_elements: val.ocr_elements.map(|v| v.into_iter().map(Into::into).collect()),
            document: val.document.map(Into::into),
            quality_score: val.quality_score,
            processing_warnings: val.processing_warnings.into_iter().map(Into::into).collect(),
            annotations: val.annotations.map(|v| v.into_iter().map(Into::into).collect()),
            children: val.children.map(|v| v.into_iter().map(Into::into).collect()),
            uris: val.uris.map(|v| v.into_iter().map(Into::into).collect()),
            structured_output: val.structured_output.as_ref().map(ToString::to_string),
            code_intelligence: val.code_intelligence.as_ref().map(|v| format!("{v:?}")),
            llm_usage: val.llm_usage.map(|v| v.into_iter().map(Into::into).collect()),
            formatted_content: val.formatted_content,
            ocr_internal_document: val.ocr_internal_document.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<ArchiveEntry> for kreuzberg::ArchiveEntry {
    fn from(val: ArchiveEntry) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::ArchiveEntry> for ArchiveEntry {
    fn from(val: kreuzberg::ArchiveEntry) -> Self {
        Self {
            path: val.path,
            mime_type: val.mime_type,
            result: (*val.result).into(),
        }
    }
}

impl From<ProcessingWarning> for kreuzberg::ProcessingWarning {
    fn from(val: ProcessingWarning) -> Self {
        Self {
            source: Default::default(),
            message: Default::default(),
        }
    }
}

impl From<kreuzberg::ProcessingWarning> for ProcessingWarning {
    fn from(val: kreuzberg::ProcessingWarning) -> Self {
        Self {
            source: format!("{:?}", val.source),
            message: format!("{:?}", val.message),
        }
    }
}

impl From<LlmUsage> for kreuzberg::LlmUsage {
    fn from(val: LlmUsage) -> Self {
        Self {
            model: val.model,
            source: val.source,
            input_tokens: val.input_tokens.map(|v| v as u64),
            output_tokens: val.output_tokens.map(|v| v as u64),
            total_tokens: val.total_tokens.map(|v| v as u64),
            estimated_cost: val.estimated_cost,
            finish_reason: val.finish_reason,
        }
    }
}

impl From<kreuzberg::LlmUsage> for LlmUsage {
    fn from(val: kreuzberg::LlmUsage) -> Self {
        Self {
            model: val.model,
            source: val.source,
            input_tokens: val.input_tokens.map(|v| v as i64),
            output_tokens: val.output_tokens.map(|v| v as i64),
            total_tokens: val.total_tokens.map(|v| v as i64),
            estimated_cost: val.estimated_cost,
            finish_reason: val.finish_reason,
        }
    }
}

impl From<Chunk> for kreuzberg::Chunk {
    fn from(val: Chunk) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::Chunk> for Chunk {
    fn from(val: kreuzberg::Chunk) -> Self {
        Self {
            content: val.content,
            chunk_type: serde_json::to_value(val.chunk_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            embedding: val.embedding,
            metadata: val.metadata.into(),
        }
    }
}

impl From<HeadingContext> for kreuzberg::HeadingContext {
    fn from(val: HeadingContext) -> Self {
        Self {
            headings: val.headings.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<kreuzberg::HeadingContext> for HeadingContext {
    fn from(val: kreuzberg::HeadingContext) -> Self {
        Self {
            headings: val.headings.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<HeadingLevel> for kreuzberg::HeadingLevel {
    fn from(val: HeadingLevel) -> Self {
        Self {
            level: val.level,
            text: val.text,
        }
    }
}

impl From<kreuzberg::HeadingLevel> for HeadingLevel {
    fn from(val: kreuzberg::HeadingLevel) -> Self {
        Self {
            level: val.level,
            text: val.text,
        }
    }
}

impl From<ChunkMetadata> for kreuzberg::ChunkMetadata {
    fn from(val: ChunkMetadata) -> Self {
        Self {
            byte_start: val.byte_start as usize,
            byte_end: val.byte_end as usize,
            token_count: val.token_count.map(|v| v as usize),
            chunk_index: val.chunk_index as usize,
            total_chunks: val.total_chunks as usize,
            first_page: val.first_page.map(|v| v as usize),
            last_page: val.last_page.map(|v| v as usize),
            heading_context: val.heading_context.map(Into::into),
        }
    }
}

impl From<kreuzberg::ChunkMetadata> for ChunkMetadata {
    fn from(val: kreuzberg::ChunkMetadata) -> Self {
        Self {
            byte_start: val.byte_start as i64,
            byte_end: val.byte_end as i64,
            token_count: val.token_count.map(|v| v as i64),
            chunk_index: val.chunk_index as i64,
            total_chunks: val.total_chunks as i64,
            first_page: val.first_page.map(|v| v as i64),
            last_page: val.last_page.map(|v| v as i64),
            heading_context: val.heading_context.map(Into::into),
        }
    }
}

impl From<ExtractedImage> for kreuzberg::ExtractedImage {
    fn from(val: ExtractedImage) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::ExtractedImage> for ExtractedImage {
    fn from(val: kreuzberg::ExtractedImage) -> Self {
        Self {
            data: val.data.to_vec(),
            format: format!("{:?}", val.format),
            image_index: val.image_index as i64,
            page_number: val.page_number.map(|v| v as i64),
            width: val.width,
            height: val.height,
            colorspace: val.colorspace,
            bits_per_component: val.bits_per_component,
            is_mask: val.is_mask,
            description: val.description,
            ocr_result: val.ocr_result.map(|v| (*v).into()),
            bounding_box: val.bounding_box.as_ref().map(|v| format!("{v:?}")),
            source_path: val.source_path,
        }
    }
}

impl From<ElementMetadata> for kreuzberg::ElementMetadata {
    fn from(val: ElementMetadata) -> Self {
        Self {
            page_number: val.page_number.map(|v| v as usize),
            filename: val.filename,
            coordinates: Default::default(),
            element_index: val.element_index.map(|v| v as usize),
            additional: val.additional.into_iter().collect(),
        }
    }
}

impl From<kreuzberg::ElementMetadata> for ElementMetadata {
    fn from(val: kreuzberg::ElementMetadata) -> Self {
        Self {
            page_number: val.page_number.map(|v| v as i64),
            filename: val.filename,
            coordinates: val.coordinates.as_ref().map(|v| format!("{v:?}")),
            element_index: val.element_index.map(|v| v as i64),
            additional: val.additional.into_iter().collect(),
        }
    }
}

impl From<Element> for kreuzberg::Element {
    fn from(val: Element) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::Element> for Element {
    fn from(val: kreuzberg::Element) -> Self {
        Self {
            element_id: format!("{:?}", val.element_id),
            element_type: serde_json::to_value(val.element_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            text: val.text,
            metadata: val.metadata.into(),
        }
    }
}

impl From<ExcelWorkbook> for kreuzberg::ExcelWorkbook {
    fn from(val: ExcelWorkbook) -> Self {
        Self {
            sheets: val.sheets.into_iter().map(Into::into).collect(),
            metadata: val.metadata.into_iter().collect(),
        }
    }
}

impl From<kreuzberg::ExcelWorkbook> for ExcelWorkbook {
    fn from(val: kreuzberg::ExcelWorkbook) -> Self {
        Self {
            sheets: val.sheets.into_iter().map(Into::into).collect(),
            metadata: val.metadata.into_iter().collect(),
        }
    }
}

impl From<ExcelSheet> for kreuzberg::ExcelSheet {
    fn from(val: ExcelSheet) -> Self {
        Self {
            name: val.name,
            markdown: val.markdown,
            row_count: val.row_count as usize,
            col_count: val.col_count as usize,
            cell_count: val.cell_count as usize,
            table_cells: val.table_cells,
        }
    }
}

impl From<kreuzberg::ExcelSheet> for ExcelSheet {
    fn from(val: kreuzberg::ExcelSheet) -> Self {
        Self {
            name: val.name,
            markdown: val.markdown,
            row_count: val.row_count as i64,
            col_count: val.col_count as i64,
            cell_count: val.cell_count as i64,
            table_cells: val.table_cells,
        }
    }
}

impl From<XmlExtractionResult> for kreuzberg::XmlExtractionResult {
    fn from(val: XmlExtractionResult) -> Self {
        Self {
            content: val.content,
            element_count: val.element_count as usize,
            unique_elements: val.unique_elements,
        }
    }
}

impl From<kreuzberg::XmlExtractionResult> for XmlExtractionResult {
    fn from(val: kreuzberg::XmlExtractionResult) -> Self {
        Self {
            content: val.content,
            element_count: val.element_count as i64,
            unique_elements: val.unique_elements,
        }
    }
}

impl From<TextExtractionResult> for kreuzberg::TextExtractionResult {
    fn from(val: TextExtractionResult) -> Self {
        Self {
            content: val.content,
            line_count: val.line_count as usize,
            word_count: val.word_count as usize,
            character_count: val.character_count as usize,
            headers: val.headers,
            links: Default::default(),
            code_blocks: Default::default(),
        }
    }
}

impl From<kreuzberg::TextExtractionResult> for TextExtractionResult {
    fn from(val: kreuzberg::TextExtractionResult) -> Self {
        Self {
            content: val.content,
            line_count: val.line_count as i64,
            word_count: val.word_count as i64,
            character_count: val.character_count as i64,
            headers: val.headers,
            links: val
                .links
                .as_ref()
                .map(|v| v.iter().map(|i| format!("{:?}", i)).collect()),
            code_blocks: val
                .code_blocks
                .as_ref()
                .map(|v| v.iter().map(|i| format!("{:?}", i)).collect()),
        }
    }
}

impl From<PptxExtractionResult> for kreuzberg::PptxExtractionResult {
    fn from(val: PptxExtractionResult) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::PptxExtractionResult> for PptxExtractionResult {
    fn from(val: kreuzberg::PptxExtractionResult) -> Self {
        Self {
            content: val.content,
            metadata: val.metadata.into(),
            slide_count: val.slide_count as i64,
            image_count: val.image_count as i64,
            table_count: val.table_count as i64,
            images: val.images.into_iter().map(Into::into).collect(),
            page_structure: val.page_structure.map(Into::into),
            page_contents: val.page_contents.map(|v| v.into_iter().map(Into::into).collect()),
            document: val.document.map(Into::into),
            hyperlinks: val.hyperlinks.iter().map(|i| format!("{:?}", i)).collect(),
            office_metadata: val.office_metadata.into_iter().collect(),
        }
    }
}

impl From<EmailExtractionResult> for kreuzberg::EmailExtractionResult {
    fn from(val: EmailExtractionResult) -> Self {
        Self {
            subject: val.subject,
            from_email: val.from_email,
            to_emails: val.to_emails,
            cc_emails: val.cc_emails,
            bcc_emails: val.bcc_emails,
            date: val.date,
            message_id: val.message_id,
            plain_text: val.plain_text,
            html_content: val.html_content,
            cleaned_text: val.cleaned_text,
            attachments: val.attachments.into_iter().map(Into::into).collect(),
            metadata: val.metadata.into_iter().collect(),
        }
    }
}

impl From<kreuzberg::EmailExtractionResult> for EmailExtractionResult {
    fn from(val: kreuzberg::EmailExtractionResult) -> Self {
        Self {
            subject: val.subject,
            from_email: val.from_email,
            to_emails: val.to_emails,
            cc_emails: val.cc_emails,
            bcc_emails: val.bcc_emails,
            date: val.date,
            message_id: val.message_id,
            plain_text: val.plain_text,
            html_content: val.html_content,
            cleaned_text: val.cleaned_text,
            attachments: val.attachments.into_iter().map(Into::into).collect(),
            metadata: val.metadata.into_iter().collect(),
        }
    }
}

impl From<EmailAttachment> for kreuzberg::EmailAttachment {
    fn from(val: EmailAttachment) -> Self {
        Self {
            name: val.name,
            filename: val.filename,
            mime_type: val.mime_type,
            size: val.size.map(|v| v as usize),
            is_image: val.is_image,
            data: val.data.map(Into::into),
        }
    }
}

impl From<kreuzberg::EmailAttachment> for EmailAttachment {
    fn from(val: kreuzberg::EmailAttachment) -> Self {
        Self {
            name: val.name,
            filename: val.filename,
            mime_type: val.mime_type,
            size: val.size.map(|v| v as i64),
            is_image: val.is_image,
            data: val.data.map(|v| v.to_vec()).map(|v| v.to_vec()),
        }
    }
}

impl From<kreuzberg::OcrExtractionResult> for OcrExtractionResult {
    fn from(val: kreuzberg::OcrExtractionResult) -> Self {
        Self {
            content: val.content,
            mime_type: val.mime_type,
            metadata: val.metadata.into_iter().map(|(k, v)| (k, v.to_string())).collect(),
            tables: val.tables.into_iter().map(Into::into).collect(),
            ocr_elements: val.ocr_elements.map(|v| v.into_iter().map(Into::into).collect()),
            internal_document: val.internal_document.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<kreuzberg::OcrTable> for OcrTable {
    fn from(val: kreuzberg::OcrTable) -> Self {
        Self {
            cells: val.cells,
            markdown: val.markdown,
            page_number: val.page_number as i64,
            bounding_box: val.bounding_box.map(Into::into),
        }
    }
}

impl From<kreuzberg::OcrTableBoundingBox> for OcrTableBoundingBox {
    fn from(val: kreuzberg::OcrTableBoundingBox) -> Self {
        Self {
            left: val.left,
            top: val.top,
            right: val.right,
            bottom: val.bottom,
        }
    }
}

impl From<ImagePreprocessingConfig> for kreuzberg::ImagePreprocessingConfig {
    fn from(val: ImagePreprocessingConfig) -> Self {
        Self {
            target_dpi: val.target_dpi,
            auto_rotate: val.auto_rotate,
            deskew: val.deskew,
            denoise: val.denoise,
            contrast_enhance: val.contrast_enhance,
            binarization_method: val.binarization_method,
            invert_colors: val.invert_colors,
        }
    }
}

impl From<kreuzberg::ImagePreprocessingConfig> for ImagePreprocessingConfig {
    fn from(val: kreuzberg::ImagePreprocessingConfig) -> Self {
        Self {
            target_dpi: val.target_dpi,
            auto_rotate: val.auto_rotate,
            deskew: val.deskew,
            denoise: val.denoise,
            contrast_enhance: val.contrast_enhance,
            binarization_method: val.binarization_method,
            invert_colors: val.invert_colors,
        }
    }
}

impl From<TesseractConfig> for kreuzberg::TesseractConfig {
    fn from(val: TesseractConfig) -> Self {
        Self {
            language: val.language,
            psm: val.psm,
            output_format: val.output_format,
            oem: val.oem,
            min_confidence: val.min_confidence,
            preprocessing: val.preprocessing.map(Into::into),
            enable_table_detection: val.enable_table_detection,
            table_min_confidence: val.table_min_confidence,
            table_column_threshold: val.table_column_threshold,
            table_row_threshold_ratio: val.table_row_threshold_ratio,
            use_cache: val.use_cache,
            classify_use_pre_adapted_templates: val.classify_use_pre_adapted_templates,
            language_model_ngram_on: val.language_model_ngram_on,
            tessedit_dont_blkrej_good_wds: val.tessedit_dont_blkrej_good_wds,
            tessedit_dont_rowrej_good_wds: val.tessedit_dont_rowrej_good_wds,
            tessedit_enable_dict_correction: val.tessedit_enable_dict_correction,
            tessedit_char_whitelist: val.tessedit_char_whitelist,
            tessedit_char_blacklist: val.tessedit_char_blacklist,
            tessedit_use_primary_params_model: val.tessedit_use_primary_params_model,
            textord_space_size_is_variable: val.textord_space_size_is_variable,
            thresholding_method: val.thresholding_method,
        }
    }
}

impl From<kreuzberg::TesseractConfig> for TesseractConfig {
    fn from(val: kreuzberg::TesseractConfig) -> Self {
        Self {
            language: val.language,
            psm: val.psm,
            output_format: val.output_format,
            oem: val.oem,
            min_confidence: val.min_confidence,
            preprocessing: val.preprocessing.map(Into::into),
            enable_table_detection: val.enable_table_detection,
            table_min_confidence: val.table_min_confidence,
            table_column_threshold: val.table_column_threshold,
            table_row_threshold_ratio: val.table_row_threshold_ratio,
            use_cache: val.use_cache,
            classify_use_pre_adapted_templates: val.classify_use_pre_adapted_templates,
            language_model_ngram_on: val.language_model_ngram_on,
            tessedit_dont_blkrej_good_wds: val.tessedit_dont_blkrej_good_wds,
            tessedit_dont_rowrej_good_wds: val.tessedit_dont_rowrej_good_wds,
            tessedit_enable_dict_correction: val.tessedit_enable_dict_correction,
            tessedit_char_whitelist: val.tessedit_char_whitelist,
            tessedit_char_blacklist: val.tessedit_char_blacklist,
            tessedit_use_primary_params_model: val.tessedit_use_primary_params_model,
            textord_space_size_is_variable: val.textord_space_size_is_variable,
            thresholding_method: val.thresholding_method,
        }
    }
}

impl From<ImagePreprocessingMetadata> for kreuzberg::ImagePreprocessingMetadata {
    fn from(val: ImagePreprocessingMetadata) -> Self {
        Self {
            original_dimensions: Default::default(),
            original_dpi: Default::default(),
            target_dpi: val.target_dpi,
            scale_factor: val.scale_factor,
            auto_adjusted: val.auto_adjusted,
            final_dpi: val.final_dpi,
            new_dimensions: Default::default(),
            resample_method: val.resample_method,
            dimension_clamped: val.dimension_clamped,
            calculated_dpi: val.calculated_dpi,
            skipped_resize: val.skipped_resize,
            resize_error: val.resize_error,
        }
    }
}

impl From<kreuzberg::ImagePreprocessingMetadata> for ImagePreprocessingMetadata {
    fn from(val: kreuzberg::ImagePreprocessingMetadata) -> Self {
        Self {
            original_dimensions: format!("{:?}", val.original_dimensions),
            original_dpi: format!("{:?}", val.original_dpi),
            target_dpi: val.target_dpi,
            scale_factor: val.scale_factor,
            auto_adjusted: val.auto_adjusted,
            final_dpi: val.final_dpi,
            new_dimensions: val.new_dimensions.as_ref().map(|v| format!("{v:?}")),
            resample_method: val.resample_method,
            dimension_clamped: val.dimension_clamped,
            calculated_dpi: val.calculated_dpi,
            skipped_resize: val.skipped_resize,
            resize_error: val.resize_error,
        }
    }
}

impl From<Metadata> for kreuzberg::Metadata {
    fn from(val: Metadata) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::Metadata> for Metadata {
    fn from(val: kreuzberg::Metadata) -> Self {
        Self {
            title: val.title,
            subject: val.subject,
            authors: val.authors,
            keywords: val.keywords,
            language: val.language,
            created_at: val.created_at,
            modified_at: val.modified_at,
            created_by: val.created_by,
            modified_by: val.modified_by,
            pages: val.pages.map(Into::into),
            format: val.format.as_ref().map(|v| {
                serde_json::to_value(v)
                    .ok()
                    .and_then(|s| s.as_str().map(String::from))
                    .unwrap_or_default()
            }),
            image_preprocessing: val.image_preprocessing.map(Into::into),
            json_schema: val.json_schema.as_ref().map(ToString::to_string),
            error: val.error.map(Into::into),
            extraction_duration_ms: val.extraction_duration_ms.map(|v| v as i64),
            category: val.category,
            tags: val.tags,
            document_version: val.document_version,
            abstract_text: val.abstract_text,
            output_format: val.output_format,
            additional: format!("{:?}", val.additional),
        }
    }
}

impl From<ExcelMetadata> for kreuzberg::ExcelMetadata {
    fn from(val: ExcelMetadata) -> Self {
        Self {
            sheet_count: val.sheet_count as usize,
            sheet_names: val.sheet_names,
        }
    }
}

impl From<kreuzberg::ExcelMetadata> for ExcelMetadata {
    fn from(val: kreuzberg::ExcelMetadata) -> Self {
        Self {
            sheet_count: val.sheet_count as i64,
            sheet_names: val.sheet_names,
        }
    }
}

impl From<EmailMetadata> for kreuzberg::EmailMetadata {
    fn from(val: EmailMetadata) -> Self {
        Self {
            from_email: val.from_email,
            from_name: val.from_name,
            to_emails: val.to_emails,
            cc_emails: val.cc_emails,
            bcc_emails: val.bcc_emails,
            message_id: val.message_id,
            attachments: val.attachments,
        }
    }
}

impl From<kreuzberg::EmailMetadata> for EmailMetadata {
    fn from(val: kreuzberg::EmailMetadata) -> Self {
        Self {
            from_email: val.from_email,
            from_name: val.from_name,
            to_emails: val.to_emails,
            cc_emails: val.cc_emails,
            bcc_emails: val.bcc_emails,
            message_id: val.message_id,
            attachments: val.attachments,
        }
    }
}

impl From<ArchiveMetadata> for kreuzberg::ArchiveMetadata {
    fn from(val: ArchiveMetadata) -> Self {
        Self {
            format: Default::default(),
            file_count: val.file_count as usize,
            file_list: val.file_list,
            total_size: val.total_size as usize,
            compressed_size: val.compressed_size.map(|v| v as usize),
        }
    }
}

impl From<kreuzberg::ArchiveMetadata> for ArchiveMetadata {
    fn from(val: kreuzberg::ArchiveMetadata) -> Self {
        Self {
            format: format!("{:?}", val.format),
            file_count: val.file_count as i64,
            file_list: val.file_list,
            total_size: val.total_size as i64,
            compressed_size: val.compressed_size.map(|v| v as i64),
        }
    }
}

impl From<XmlMetadata> for kreuzberg::XmlMetadata {
    fn from(val: XmlMetadata) -> Self {
        Self {
            element_count: val.element_count as usize,
            unique_elements: val.unique_elements,
        }
    }
}

impl From<kreuzberg::XmlMetadata> for XmlMetadata {
    fn from(val: kreuzberg::XmlMetadata) -> Self {
        Self {
            element_count: val.element_count as i64,
            unique_elements: val.unique_elements,
        }
    }
}

impl From<TextMetadata> for kreuzberg::TextMetadata {
    fn from(val: TextMetadata) -> Self {
        Self {
            line_count: val.line_count as usize,
            word_count: val.word_count as usize,
            character_count: val.character_count as usize,
            headers: val.headers,
            links: Default::default(),
            code_blocks: Default::default(),
        }
    }
}

impl From<kreuzberg::TextMetadata> for TextMetadata {
    fn from(val: kreuzberg::TextMetadata) -> Self {
        Self {
            line_count: val.line_count as i64,
            word_count: val.word_count as i64,
            character_count: val.character_count as i64,
            headers: val.headers,
            links: val
                .links
                .as_ref()
                .map(|v| v.iter().map(|i| format!("{:?}", i)).collect()),
            code_blocks: val
                .code_blocks
                .as_ref()
                .map(|v| v.iter().map(|i| format!("{:?}", i)).collect()),
        }
    }
}

impl From<HeaderMetadata> for kreuzberg::HeaderMetadata {
    fn from(val: HeaderMetadata) -> Self {
        Self {
            level: val.level,
            text: val.text,
            id: val.id,
            depth: val.depth as usize,
            html_offset: val.html_offset as usize,
        }
    }
}

impl From<kreuzberg::HeaderMetadata> for HeaderMetadata {
    fn from(val: kreuzberg::HeaderMetadata) -> Self {
        Self {
            level: val.level,
            text: val.text,
            id: val.id,
            depth: val.depth as i64,
            html_offset: val.html_offset as i64,
        }
    }
}

impl From<LinkMetadata> for kreuzberg::LinkMetadata {
    fn from(val: LinkMetadata) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::LinkMetadata> for LinkMetadata {
    fn from(val: kreuzberg::LinkMetadata) -> Self {
        Self {
            href: val.href,
            text: val.text,
            title: val.title,
            link_type: serde_json::to_value(val.link_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            rel: val.rel,
            attributes: val.attributes.iter().map(|i| format!("{:?}", i)).collect(),
        }
    }
}

impl From<ImageMetadataType> for kreuzberg::ImageMetadataType {
    fn from(val: ImageMetadataType) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::ImageMetadataType> for ImageMetadataType {
    fn from(val: kreuzberg::ImageMetadataType) -> Self {
        Self {
            src: val.src,
            alt: val.alt,
            title: val.title,
            dimensions: val.dimensions.as_ref().map(|v| format!("{v:?}")),
            image_type: serde_json::to_value(val.image_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            attributes: val.attributes.iter().map(|i| format!("{:?}", i)).collect(),
        }
    }
}

impl From<StructuredData> for kreuzberg::StructuredData {
    fn from(val: StructuredData) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::StructuredData> for StructuredData {
    fn from(val: kreuzberg::StructuredData) -> Self {
        Self {
            data_type: serde_json::to_value(val.data_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            raw_json: val.raw_json,
            schema_type: val.schema_type,
        }
    }
}

impl From<HtmlMetadata> for kreuzberg::HtmlMetadata {
    fn from(val: HtmlMetadata) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::HtmlMetadata> for HtmlMetadata {
    fn from(val: kreuzberg::HtmlMetadata) -> Self {
        Self {
            title: val.title,
            description: val.description,
            keywords: val.keywords,
            author: val.author,
            canonical_url: val.canonical_url,
            base_href: val.base_href,
            language: val.language,
            text_direction: val.text_direction.as_ref().map(|v| {
                serde_json::to_value(v)
                    .ok()
                    .and_then(|s| s.as_str().map(String::from))
                    .unwrap_or_default()
            }),
            open_graph: val.open_graph.into_iter().collect(),
            twitter_card: val.twitter_card.into_iter().collect(),
            meta_tags: val.meta_tags.into_iter().collect(),
            headers: val.headers.into_iter().map(Into::into).collect(),
            links: val.links.into_iter().map(Into::into).collect(),
            images: val.images.into_iter().map(Into::into).collect(),
            structured_data: val.structured_data.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<OcrMetadata> for kreuzberg::OcrMetadata {
    fn from(val: OcrMetadata) -> Self {
        Self {
            language: val.language,
            psm: val.psm,
            output_format: val.output_format,
            table_count: val.table_count as usize,
            table_rows: val.table_rows.map(|v| v as usize),
            table_cols: val.table_cols.map(|v| v as usize),
        }
    }
}

impl From<kreuzberg::OcrMetadata> for OcrMetadata {
    fn from(val: kreuzberg::OcrMetadata) -> Self {
        Self {
            language: val.language,
            psm: val.psm,
            output_format: val.output_format,
            table_count: val.table_count as i64,
            table_rows: val.table_rows.map(|v| v as i64),
            table_cols: val.table_cols.map(|v| v as i64),
        }
    }
}

impl From<ErrorMetadata> for kreuzberg::ErrorMetadata {
    fn from(val: ErrorMetadata) -> Self {
        Self {
            error_type: val.error_type,
            message: val.message,
        }
    }
}

impl From<kreuzberg::ErrorMetadata> for ErrorMetadata {
    fn from(val: kreuzberg::ErrorMetadata) -> Self {
        Self {
            error_type: val.error_type,
            message: val.message,
        }
    }
}

impl From<PptxMetadata> for kreuzberg::PptxMetadata {
    fn from(val: PptxMetadata) -> Self {
        Self {
            slide_count: val.slide_count as usize,
            slide_names: val.slide_names,
            image_count: val.image_count.map(|v| v as usize),
            table_count: val.table_count.map(|v| v as usize),
        }
    }
}

impl From<kreuzberg::PptxMetadata> for PptxMetadata {
    fn from(val: kreuzberg::PptxMetadata) -> Self {
        Self {
            slide_count: val.slide_count as i64,
            slide_names: val.slide_names,
            image_count: val.image_count.map(|v| v as i64),
            table_count: val.table_count.map(|v| v as i64),
        }
    }
}

impl From<DocxMetadata> for kreuzberg::DocxMetadata {
    fn from(val: DocxMetadata) -> Self {
        Self {
            core_properties: Default::default(),
            app_properties: Default::default(),
            custom_properties: val.custom_properties.map(|m| {
                m.into_iter()
                    .map(|(k, v)| (k, serde_json::from_str(&v).unwrap_or_default()))
                    .collect()
            }),
        }
    }
}

impl From<kreuzberg::DocxMetadata> for DocxMetadata {
    fn from(val: kreuzberg::DocxMetadata) -> Self {
        Self {
            core_properties: val.core_properties.as_ref().map(|v| format!("{v:?}")),
            app_properties: val.app_properties.as_ref().map(|v| format!("{v:?}")),
            custom_properties: val
                .custom_properties
                .map(|m| m.into_iter().map(|(k, v)| (k, v.to_string())).collect()),
        }
    }
}

impl From<CsvMetadata> for kreuzberg::CsvMetadata {
    fn from(val: CsvMetadata) -> Self {
        Self {
            row_count: val.row_count as usize,
            column_count: val.column_count as usize,
            delimiter: val.delimiter,
            has_header: val.has_header,
            column_types: val.column_types,
        }
    }
}

impl From<kreuzberg::CsvMetadata> for CsvMetadata {
    fn from(val: kreuzberg::CsvMetadata) -> Self {
        Self {
            row_count: val.row_count as i64,
            column_count: val.column_count as i64,
            delimiter: val.delimiter,
            has_header: val.has_header,
            column_types: val.column_types,
        }
    }
}

impl From<BibtexMetadata> for kreuzberg::BibtexMetadata {
    fn from(val: BibtexMetadata) -> Self {
        Self {
            entry_count: val.entry_count as usize,
            citation_keys: val.citation_keys,
            authors: val.authors,
            year_range: val.year_range.map(Into::into),
            entry_types: val
                .entry_types
                .map(|m| m.into_iter().map(|(k, v)| (k, v as usize)).collect()),
        }
    }
}

impl From<kreuzberg::BibtexMetadata> for BibtexMetadata {
    fn from(val: kreuzberg::BibtexMetadata) -> Self {
        Self {
            entry_count: val.entry_count as i64,
            citation_keys: val.citation_keys,
            authors: val.authors,
            year_range: val.year_range.map(Into::into),
            entry_types: val
                .entry_types
                .as_ref()
                .map(|m| m.iter().map(|(k, v)| (k.clone(), *v as i64)).collect()),
        }
    }
}

impl From<CitationMetadata> for kreuzberg::CitationMetadata {
    fn from(val: CitationMetadata) -> Self {
        Self {
            citation_count: val.citation_count as usize,
            format: val.format,
            authors: val.authors,
            year_range: val.year_range.map(Into::into),
            dois: val.dois,
            keywords: val.keywords,
        }
    }
}

impl From<kreuzberg::CitationMetadata> for CitationMetadata {
    fn from(val: kreuzberg::CitationMetadata) -> Self {
        Self {
            citation_count: val.citation_count as i64,
            format: val.format,
            authors: val.authors,
            year_range: val.year_range.map(Into::into),
            dois: val.dois,
            keywords: val.keywords,
        }
    }
}

impl From<YearRange> for kreuzberg::YearRange {
    fn from(val: YearRange) -> Self {
        Self {
            min: val.min,
            max: val.max,
            years: val.years,
        }
    }
}

impl From<kreuzberg::YearRange> for YearRange {
    fn from(val: kreuzberg::YearRange) -> Self {
        Self {
            min: val.min,
            max: val.max,
            years: val.years,
        }
    }
}

impl From<FictionBookMetadata> for kreuzberg::FictionBookMetadata {
    fn from(val: FictionBookMetadata) -> Self {
        Self {
            genres: val.genres,
            sequences: val.sequences,
            annotation: val.annotation,
        }
    }
}

impl From<kreuzberg::FictionBookMetadata> for FictionBookMetadata {
    fn from(val: kreuzberg::FictionBookMetadata) -> Self {
        Self {
            genres: val.genres,
            sequences: val.sequences,
            annotation: val.annotation,
        }
    }
}

impl From<DbfMetadata> for kreuzberg::DbfMetadata {
    fn from(val: DbfMetadata) -> Self {
        Self {
            record_count: val.record_count as usize,
            field_count: val.field_count as usize,
            fields: val.fields.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<kreuzberg::DbfMetadata> for DbfMetadata {
    fn from(val: kreuzberg::DbfMetadata) -> Self {
        Self {
            record_count: val.record_count as i64,
            field_count: val.field_count as i64,
            fields: val.fields.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<DbfFieldInfo> for kreuzberg::DbfFieldInfo {
    fn from(val: DbfFieldInfo) -> Self {
        Self {
            name: val.name,
            field_type: val.field_type,
        }
    }
}

impl From<kreuzberg::DbfFieldInfo> for DbfFieldInfo {
    fn from(val: kreuzberg::DbfFieldInfo) -> Self {
        Self {
            name: val.name,
            field_type: val.field_type,
        }
    }
}

impl From<JatsMetadata> for kreuzberg::JatsMetadata {
    fn from(val: JatsMetadata) -> Self {
        Self {
            copyright: val.copyright,
            license: val.license,
            history_dates: val.history_dates.into_iter().collect(),
            contributor_roles: val.contributor_roles.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<kreuzberg::JatsMetadata> for JatsMetadata {
    fn from(val: kreuzberg::JatsMetadata) -> Self {
        Self {
            copyright: val.copyright,
            license: val.license,
            history_dates: val.history_dates.into_iter().collect(),
            contributor_roles: val.contributor_roles.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<ContributorRole> for kreuzberg::ContributorRole {
    fn from(val: ContributorRole) -> Self {
        Self {
            name: val.name,
            role: val.role,
        }
    }
}

impl From<kreuzberg::ContributorRole> for ContributorRole {
    fn from(val: kreuzberg::ContributorRole) -> Self {
        Self {
            name: val.name,
            role: val.role,
        }
    }
}

impl From<EpubMetadata> for kreuzberg::EpubMetadata {
    fn from(val: EpubMetadata) -> Self {
        Self {
            coverage: val.coverage,
            dc_format: val.dc_format,
            relation: val.relation,
            source: val.source,
            dc_type: val.dc_type,
            cover_image: val.cover_image,
        }
    }
}

impl From<kreuzberg::EpubMetadata> for EpubMetadata {
    fn from(val: kreuzberg::EpubMetadata) -> Self {
        Self {
            coverage: val.coverage,
            dc_format: val.dc_format,
            relation: val.relation,
            source: val.source,
            dc_type: val.dc_type,
            cover_image: val.cover_image,
        }
    }
}

impl From<PstMetadata> for kreuzberg::PstMetadata {
    fn from(val: PstMetadata) -> Self {
        Self {
            message_count: val.message_count as usize,
        }
    }
}

impl From<kreuzberg::PstMetadata> for PstMetadata {
    fn from(val: kreuzberg::PstMetadata) -> Self {
        Self {
            message_count: val.message_count as i64,
        }
    }
}

impl From<OcrConfidence> for kreuzberg::OcrConfidence {
    fn from(val: OcrConfidence) -> Self {
        Self {
            detection: val.detection,
            recognition: val.recognition,
        }
    }
}

impl From<kreuzberg::OcrConfidence> for OcrConfidence {
    fn from(val: kreuzberg::OcrConfidence) -> Self {
        Self {
            detection: val.detection,
            recognition: val.recognition,
        }
    }
}

impl From<OcrRotation> for kreuzberg::OcrRotation {
    fn from(val: OcrRotation) -> Self {
        Self {
            angle_degrees: val.angle_degrees,
            confidence: val.confidence,
        }
    }
}

impl From<kreuzberg::OcrRotation> for OcrRotation {
    fn from(val: kreuzberg::OcrRotation) -> Self {
        Self {
            angle_degrees: val.angle_degrees,
            confidence: val.confidence,
        }
    }
}

impl From<OcrElement> for kreuzberg::OcrElement {
    fn from(val: OcrElement) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::OcrElement> for OcrElement {
    fn from(val: kreuzberg::OcrElement) -> Self {
        Self {
            text: val.text,
            geometry: serde_json::to_value(val.geometry)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            confidence: val.confidence.into(),
            level: serde_json::to_value(val.level)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            rotation: val.rotation.map(Into::into),
            page_number: val.page_number as i64,
            parent_id: val.parent_id,
            backend_metadata: val
                .backend_metadata
                .into_iter()
                .map(|(k, v)| (k, v.to_string()))
                .collect(),
        }
    }
}

impl From<OcrElementConfig> for kreuzberg::OcrElementConfig {
    fn from(val: OcrElementConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::OcrElementConfig> for OcrElementConfig {
    fn from(val: kreuzberg::OcrElementConfig) -> Self {
        Self {
            include_elements: val.include_elements,
            min_level: serde_json::to_value(val.min_level)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            min_confidence: val.min_confidence,
            build_hierarchy: val.build_hierarchy,
        }
    }
}

impl From<PageStructure> for kreuzberg::PageStructure {
    fn from(val: PageStructure) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::PageStructure> for PageStructure {
    fn from(val: kreuzberg::PageStructure) -> Self {
        Self {
            total_count: val.total_count as i64,
            unit_type: serde_json::to_value(val.unit_type)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            boundaries: val.boundaries.map(|v| v.into_iter().map(Into::into).collect()),
            pages: val.pages.map(|v| v.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<PageBoundary> for kreuzberg::PageBoundary {
    fn from(val: PageBoundary) -> Self {
        Self {
            byte_start: val.byte_start as usize,
            byte_end: val.byte_end as usize,
            page_number: val.page_number as usize,
        }
    }
}

impl From<kreuzberg::PageBoundary> for PageBoundary {
    fn from(val: kreuzberg::PageBoundary) -> Self {
        Self {
            byte_start: val.byte_start as i64,
            byte_end: val.byte_end as i64,
            page_number: val.page_number as i64,
        }
    }
}

impl From<PageInfo> for kreuzberg::PageInfo {
    fn from(val: PageInfo) -> Self {
        Self {
            number: val.number as usize,
            title: val.title,
            dimensions: Default::default(),
            image_count: val.image_count.map(|v| v as usize),
            table_count: val.table_count.map(|v| v as usize),
            hidden: val.hidden,
            is_blank: val.is_blank,
        }
    }
}

impl From<kreuzberg::PageInfo> for PageInfo {
    fn from(val: kreuzberg::PageInfo) -> Self {
        Self {
            number: val.number as i64,
            title: val.title,
            dimensions: val.dimensions.as_ref().map(|v| format!("{v:?}")),
            image_count: val.image_count.map(|v| v as i64),
            table_count: val.table_count.map(|v| v as i64),
            hidden: val.hidden,
            is_blank: val.is_blank,
        }
    }
}

impl From<PageContent> for kreuzberg::PageContent {
    fn from(val: PageContent) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::PageContent> for PageContent {
    fn from(val: kreuzberg::PageContent) -> Self {
        Self {
            page_number: val.page_number as i64,
            content: val.content,
            tables: val.tables.iter().map(|i| format!("{:?}", i)).collect(),
            images: val.images.into_iter().map(|v| (*v).clone().into()).collect(),
            hierarchy: val.hierarchy.map(Into::into),
            is_blank: val.is_blank,
            layout_regions: val.layout_regions.map(|v| v.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<LayoutRegion> for kreuzberg::LayoutRegion {
    fn from(val: LayoutRegion) -> Self {
        Self {
            class: val.class,
            confidence: val.confidence,
            bounding_box: Default::default(),
            area_fraction: val.area_fraction,
        }
    }
}

impl From<kreuzberg::LayoutRegion> for LayoutRegion {
    fn from(val: kreuzberg::LayoutRegion) -> Self {
        Self {
            class: val.class,
            confidence: val.confidence,
            bounding_box: format!("{:?}", val.bounding_box),
            area_fraction: val.area_fraction,
        }
    }
}

impl From<PageHierarchy> for kreuzberg::PageHierarchy {
    fn from(val: PageHierarchy) -> Self {
        Self {
            block_count: val.block_count as usize,
            blocks: val.blocks.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<kreuzberg::PageHierarchy> for PageHierarchy {
    fn from(val: kreuzberg::PageHierarchy) -> Self {
        Self {
            block_count: val.block_count as i64,
            blocks: val.blocks.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<HierarchicalBlock> for kreuzberg::HierarchicalBlock {
    fn from(val: HierarchicalBlock) -> Self {
        Self {
            text: val.text,
            font_size: val.font_size,
            level: val.level,
            bbox: Default::default(),
        }
    }
}

impl From<kreuzberg::HierarchicalBlock> for HierarchicalBlock {
    fn from(val: kreuzberg::HierarchicalBlock) -> Self {
        Self {
            text: val.text,
            font_size: val.font_size,
            level: val.level,
            bbox: val.bbox.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<Uri> for kreuzberg::Uri {
    fn from(val: Uri) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::Uri> for Uri {
    fn from(val: kreuzberg::Uri) -> Self {
        Self {
            url: val.url,
            label: val.label,
            page: val.page,
            kind: serde_json::to_value(val.kind)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
        }
    }
}

impl From<kreuzberg::api::HealthResponse> for HealthResponse {
    fn from(val: kreuzberg::api::HealthResponse) -> Self {
        Self {
            status: val.status,
            version: val.version,
            plugins: val.plugins.as_ref().map(|v| format!("{v:?}")),
        }
    }
}

impl From<kreuzberg::api::InfoResponse> for InfoResponse {
    fn from(val: kreuzberg::api::InfoResponse) -> Self {
        Self {
            version: val.version,
            rust_backend: val.rust_backend,
        }
    }
}

impl From<kreuzberg::api::ApiState> for ApiState {
    fn from(val: kreuzberg::api::ApiState) -> Self {
        Self {
            default_config: (*val.default_config).clone().into(),
            extraction_service: format!("{:?}", val.extraction_service),
        }
    }
}

impl From<kreuzberg::api::CacheStatsResponse> for CacheStatsResponse {
    fn from(val: kreuzberg::api::CacheStatsResponse) -> Self {
        Self {
            directory: val.directory,
            total_files: val.total_files as i64,
            total_size_mb: val.total_size_mb,
            available_space_mb: val.available_space_mb,
            oldest_file_age_days: val.oldest_file_age_days,
            newest_file_age_days: val.newest_file_age_days,
        }
    }
}

impl From<kreuzberg::api::CacheClearResponse> for CacheClearResponse {
    fn from(val: kreuzberg::api::CacheClearResponse) -> Self {
        Self {
            directory: val.directory,
            removed_files: val.removed_files as i64,
            freed_mb: val.freed_mb,
        }
    }
}

impl From<kreuzberg::api::EmbedRequest> for EmbedRequest {
    fn from(val: kreuzberg::api::EmbedRequest) -> Self {
        Self {
            texts: val.texts,
            config: val.config.map(Into::into),
        }
    }
}

impl From<kreuzberg::api::EmbedResponse> for EmbedResponse {
    fn from(val: kreuzberg::api::EmbedResponse) -> Self {
        Self {
            embeddings: val.embeddings,
            model: val.model,
            dimensions: val.dimensions as i64,
            count: val.count as i64,
        }
    }
}

impl From<kreuzberg::api::ChunkRequest> for ChunkRequest {
    fn from(val: kreuzberg::api::ChunkRequest) -> Self {
        Self {
            text: val.text,
            config: val.config.as_ref().map(|v| format!("{v:?}")),
            chunker_type: val.chunker_type,
        }
    }
}

impl From<kreuzberg::api::ChunkResponse> for ChunkResponse {
    fn from(val: kreuzberg::api::ChunkResponse) -> Self {
        Self {
            chunks: val.chunks.iter().map(|i| format!("{:?}", i)).collect(),
            chunk_count: val.chunk_count as i64,
            config: format!("{:?}", val.config),
            input_size_bytes: val.input_size_bytes as i64,
            chunker_type: val.chunker_type,
        }
    }
}

impl From<kreuzberg::api::VersionResponse> for VersionResponse {
    fn from(val: kreuzberg::api::VersionResponse) -> Self {
        Self { version: val.version }
    }
}

impl From<kreuzberg::api::DetectResponse> for DetectResponse {
    fn from(val: kreuzberg::api::DetectResponse) -> Self {
        Self {
            mime_type: val.mime_type,
            filename: val.filename,
        }
    }
}

impl From<kreuzberg::api::ManifestEntryResponse> for ManifestEntryResponse {
    fn from(val: kreuzberg::api::ManifestEntryResponse) -> Self {
        Self {
            relative_path: val.relative_path,
            sha256: val.sha256,
            size_bytes: val.size_bytes as i64,
            source_url: val.source_url,
        }
    }
}

impl From<kreuzberg::api::ManifestResponse> for ManifestResponse {
    fn from(val: kreuzberg::api::ManifestResponse) -> Self {
        Self {
            kreuzberg_version: val.kreuzberg_version,
            total_size_bytes: val.total_size_bytes as i64,
            model_count: val.model_count as i64,
            models: val.models.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<kreuzberg::api::WarmRequest> for WarmRequest {
    fn from(val: kreuzberg::api::WarmRequest) -> Self {
        Self {
            all_embeddings: val.all_embeddings,
            embedding_model: val.embedding_model,
        }
    }
}

impl From<kreuzberg::api::WarmResponse> for WarmResponse {
    fn from(val: kreuzberg::api::WarmResponse) -> Self {
        Self {
            cache_dir: val.cache_dir,
            downloaded: val.downloaded,
            already_cached: val.already_cached,
        }
    }
}

impl From<kreuzberg::api::StructuredExtractionResponse> for StructuredExtractionResponse {
    fn from(val: kreuzberg::api::StructuredExtractionResponse) -> Self {
        Self {
            structured_output: val.structured_output.to_string(),
            content: val.content,
            mime_type: val.mime_type,
        }
    }
}

impl From<kreuzberg::api::OpenWebDocumentResponse> for OpenWebDocumentResponse {
    fn from(val: kreuzberg::api::OpenWebDocumentResponse) -> Self {
        Self {
            page_content: val.page_content,
            metadata: format!("{:?}", val.metadata),
        }
    }
}

impl From<kreuzberg::api::DoclingCompatResponse> for DoclingCompatResponse {
    fn from(val: kreuzberg::api::DoclingCompatResponse) -> Self {
        Self {
            document: format!("{:?}", val.document),
            status: val.status,
        }
    }
}

impl From<kreuzberg::mcp::ExtractFileParams> for ExtractFileParams {
    fn from(val: kreuzberg::mcp::ExtractFileParams) -> Self {
        Self {
            path: val.path,
            mime_type: val.mime_type,
            config: val.config.as_ref().map(ToString::to_string),
            pdf_password: val.pdf_password,
            response_format: val.response_format,
        }
    }
}

impl From<kreuzberg::mcp::ExtractBytesParams> for ExtractBytesParams {
    fn from(val: kreuzberg::mcp::ExtractBytesParams) -> Self {
        Self {
            data: val.data,
            mime_type: val.mime_type,
            config: val.config.as_ref().map(ToString::to_string),
            pdf_password: val.pdf_password,
            response_format: val.response_format,
        }
    }
}

impl From<kreuzberg::mcp::BatchExtractFilesParams> for BatchExtractFilesParams {
    fn from(val: kreuzberg::mcp::BatchExtractFilesParams) -> Self {
        Self {
            paths: val.paths,
            config: val.config.as_ref().map(ToString::to_string),
            pdf_password: val.pdf_password,
            file_configs: val
                .file_configs
                .as_ref()
                .map(|v| v.iter().map(|i| i.as_ref().map(ToString::to_string)).collect()),
            response_format: val.response_format,
        }
    }
}

impl From<kreuzberg::mcp::DetectMimeTypeParams> for DetectMimeTypeParams {
    fn from(val: kreuzberg::mcp::DetectMimeTypeParams) -> Self {
        Self {
            path: val.path,
            use_content: val.use_content,
        }
    }
}

impl From<kreuzberg::mcp::CacheWarmParams> for CacheWarmParams {
    fn from(val: kreuzberg::mcp::CacheWarmParams) -> Self {
        Self {
            all_embeddings: val.all_embeddings,
            embedding_model: val.embedding_model,
        }
    }
}

impl From<kreuzberg::mcp::EmbedTextParams> for EmbedTextParams {
    fn from(val: kreuzberg::mcp::EmbedTextParams) -> Self {
        Self {
            texts: val.texts,
            preset: val.preset,
            model: val.model,
            api_key: val.api_key,
        }
    }
}

impl From<kreuzberg::mcp::ExtractStructuredParams> for ExtractStructuredParams {
    fn from(val: kreuzberg::mcp::ExtractStructuredParams) -> Self {
        Self {
            path: val.path,
            schema: val.schema.to_string(),
            model: val.model,
            schema_name: val.schema_name,
            schema_description: val.schema_description,
            prompt: val.prompt,
            api_key: val.api_key,
            strict: val.strict,
        }
    }
}

impl From<kreuzberg::mcp::ChunkTextParams> for ChunkTextParams {
    fn from(val: kreuzberg::mcp::ChunkTextParams) -> Self {
        Self {
            text: val.text,
            max_characters: val.max_characters.map(|v| v as i64),
            overlap: val.overlap.map(|v| v as i64),
            chunker_type: val.chunker_type,
            topic_threshold: val.topic_threshold,
        }
    }
}

impl From<DetectedBoundary> for kreuzberg::chunking::boundary_detection::DetectedBoundary {
    fn from(val: DetectedBoundary) -> Self {
        Self {
            byte_offset: val.byte_offset as usize,
            is_header: val.is_header,
        }
    }
}

impl From<kreuzberg::chunking::boundary_detection::DetectedBoundary> for DetectedBoundary {
    fn from(val: kreuzberg::chunking::boundary_detection::DetectedBoundary) -> Self {
        Self {
            byte_offset: val.byte_offset as i64,
            is_header: val.is_header,
        }
    }
}

impl From<ChunkingResult> for kreuzberg::chunking::ChunkingResult {
    fn from(val: ChunkingResult) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::chunking::ChunkingResult> for ChunkingResult {
    fn from(val: kreuzberg::chunking::ChunkingResult) -> Self {
        Self {
            chunks: val.chunks.into_iter().map(Into::into).collect(),
            chunk_count: val.chunk_count as i64,
        }
    }
}

impl From<MergedChunk> for kreuzberg::chunking::semantic::merge::MergedChunk {
    fn from(val: MergedChunk) -> Self {
        Self {
            text: val.text,
            byte_start: val.byte_start as usize,
            byte_end: val.byte_end as usize,
        }
    }
}

impl From<kreuzberg::chunking::semantic::merge::MergedChunk> for MergedChunk {
    fn from(val: kreuzberg::chunking::semantic::merge::MergedChunk) -> Self {
        Self {
            text: val.text,
            byte_start: val.byte_start as i64,
            byte_end: val.byte_end as i64,
        }
    }
}

impl From<YakeParams> for kreuzberg::YakeParams {
    fn from(val: YakeParams) -> Self {
        Self {
            window_size: val.window_size as usize,
        }
    }
}

impl From<kreuzberg::YakeParams> for YakeParams {
    fn from(val: kreuzberg::YakeParams) -> Self {
        Self {
            window_size: val.window_size as i64,
        }
    }
}

impl From<RakeParams> for kreuzberg::RakeParams {
    fn from(val: RakeParams) -> Self {
        Self {
            min_word_length: val.min_word_length as usize,
            max_words_per_phrase: val.max_words_per_phrase as usize,
        }
    }
}

impl From<kreuzberg::RakeParams> for RakeParams {
    fn from(val: kreuzberg::RakeParams) -> Self {
        Self {
            min_word_length: val.min_word_length as i64,
            max_words_per_phrase: val.max_words_per_phrase as i64,
        }
    }
}

impl From<KeywordConfig> for kreuzberg::KeywordConfig {
    fn from(val: KeywordConfig) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::KeywordConfig> for KeywordConfig {
    fn from(val: kreuzberg::KeywordConfig) -> Self {
        Self {
            algorithm: serde_json::to_value(val.algorithm)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            max_keywords: val.max_keywords as i64,
            min_score: val.min_score,
            ngram_range: format!("{:?}", val.ngram_range),
            language: val.language,
            yake_params: val.yake_params.map(Into::into),
            rake_params: val.rake_params.map(Into::into),
        }
    }
}

impl From<Keyword> for kreuzberg::Keyword {
    fn from(val: Keyword) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::Keyword> for Keyword {
    fn from(val: kreuzberg::Keyword) -> Self {
        Self {
            text: val.text,
            score: val.score,
            algorithm: serde_json::to_value(val.algorithm)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            positions: val.positions.as_ref().map(|v| v.iter().map(|&x| x as i64).collect()),
        }
    }
}

impl From<kreuzberg::ocr::OcrCacheStats> for OcrCacheStats {
    fn from(val: kreuzberg::ocr::OcrCacheStats) -> Self {
        Self {
            total_files: val.total_files as i64,
            total_size_mb: val.total_size_mb,
        }
    }
}

impl From<RecognizedTable> for kreuzberg::RecognizedTable {
    fn from(val: RecognizedTable) -> Self {
        Self {
            detection_bbox: val.detection_bbox.into(),
            cells: val.cells,
            markdown: val.markdown,
        }
    }
}

impl From<kreuzberg::RecognizedTable> for RecognizedTable {
    fn from(val: kreuzberg::RecognizedTable) -> Self {
        Self {
            detection_bbox: val.detection_bbox.into(),
            cells: val.cells,
            markdown: val.markdown,
        }
    }
}

impl From<PaddleOcrConfig> for kreuzberg::PaddleOcrConfig {
    fn from(val: PaddleOcrConfig) -> Self {
        Self {
            language: val.language,
            cache_dir: val.cache_dir.map(Into::into),
            use_angle_cls: val.use_angle_cls,
            enable_table_detection: val.enable_table_detection,
            det_db_thresh: val.det_db_thresh,
            det_db_box_thresh: val.det_db_box_thresh,
            det_db_unclip_ratio: val.det_db_unclip_ratio,
            det_limit_side_len: val.det_limit_side_len,
            rec_batch_num: val.rec_batch_num,
            padding: val.padding,
            drop_score: val.drop_score,
            model_tier: val.model_tier,
        }
    }
}

impl From<kreuzberg::PaddleOcrConfig> for PaddleOcrConfig {
    fn from(val: kreuzberg::PaddleOcrConfig) -> Self {
        Self {
            language: val.language,
            cache_dir: val.cache_dir.map(|p| p.to_string_lossy().to_string()),
            use_angle_cls: val.use_angle_cls,
            enable_table_detection: val.enable_table_detection,
            det_db_thresh: val.det_db_thresh,
            det_db_box_thresh: val.det_db_box_thresh,
            det_db_unclip_ratio: val.det_db_unclip_ratio,
            det_limit_side_len: val.det_limit_side_len,
            rec_batch_num: val.rec_batch_num,
            padding: val.padding,
            drop_score: val.drop_score,
            model_tier: val.model_tier,
        }
    }
}

impl From<kreuzberg::ModelPaths> for ModelPaths {
    fn from(val: kreuzberg::ModelPaths) -> Self {
        Self {
            det_model: val.det_model.to_string_lossy().to_string(),
            cls_model: val.cls_model.to_string_lossy().to_string(),
            rec_model: val.rec_model.to_string_lossy().to_string(),
            dict_file: val.dict_file.to_string_lossy().to_string(),
        }
    }
}

impl From<kreuzberg::OrientationResult> for OrientationResult {
    fn from(val: kreuzberg::OrientationResult) -> Self {
        Self {
            degrees: val.degrees,
            confidence: val.confidence,
        }
    }
}

impl From<BBox> for kreuzberg::BBox {
    fn from(val: BBox) -> Self {
        Self {
            x1: val.x1,
            y1: val.y1,
            x2: val.x2,
            y2: val.y2,
        }
    }
}

impl From<kreuzberg::BBox> for BBox {
    fn from(val: kreuzberg::BBox) -> Self {
        Self {
            x1: val.x1,
            y1: val.y1,
            x2: val.x2,
            y2: val.y2,
        }
    }
}

impl From<LayoutDetection> for kreuzberg::LayoutDetection {
    fn from(val: LayoutDetection) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::LayoutDetection> for LayoutDetection {
    fn from(val: kreuzberg::LayoutDetection) -> Self {
        Self {
            class: serde_json::to_value(val.class)
                .ok()
                .and_then(|s| s.as_str().map(String::from))
                .unwrap_or_default(),
            confidence: val.confidence,
            bbox: val.bbox.into(),
        }
    }
}

impl From<DetectionResult> for kreuzberg::DetectionResult {
    fn from(val: DetectionResult) -> Self {
        let json = serde_json::to_string(&val).expect("alef: serialize binding type");
        serde_json::from_str(&json).expect("alef: deserialize to core type")
    }
}

impl From<kreuzberg::DetectionResult> for DetectionResult {
    fn from(val: kreuzberg::DetectionResult) -> Self {
        Self {
            page_width: val.page_width,
            page_height: val.page_height,
            detections: val.detections.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<EmbeddedFile> for kreuzberg::pdf::embedded_files::EmbeddedFile {
    fn from(val: EmbeddedFile) -> Self {
        Self {
            name: val.name,
            data: val.data,
            mime_type: val.mime_type,
        }
    }
}

impl From<kreuzberg::pdf::embedded_files::EmbeddedFile> for EmbeddedFile {
    fn from(val: kreuzberg::pdf::embedded_files::EmbeddedFile) -> Self {
        Self {
            name: val.name,
            data: val.data.to_vec(),
            mime_type: val.mime_type,
        }
    }
}

impl From<FontSizeCluster> for kreuzberg::pdf::FontSizeCluster {
    fn from(val: FontSizeCluster) -> Self {
        Self {
            centroid: val.centroid,
            members: Default::default(),
        }
    }
}

impl From<kreuzberg::pdf::FontSizeCluster> for FontSizeCluster {
    fn from(val: kreuzberg::pdf::FontSizeCluster) -> Self {
        Self {
            centroid: val.centroid,
            members: val.members.iter().map(|i| format!("{:?}", i)).collect(),
        }
    }
}

impl From<CharData> for kreuzberg::pdf::CharData {
    fn from(val: CharData) -> Self {
        Self {
            text: val.text,
            x: val.x,
            y: val.y,
            font_size: val.font_size,
            width: val.width,
            height: val.height,
            is_bold: val.is_bold,
            is_italic: val.is_italic,
            baseline_y: val.baseline_y,
        }
    }
}

impl From<kreuzberg::pdf::CharData> for CharData {
    fn from(val: kreuzberg::pdf::CharData) -> Self {
        Self {
            text: val.text,
            x: val.x,
            y: val.y,
            font_size: val.font_size,
            width: val.width,
            height: val.height,
            is_bold: val.is_bold,
            is_italic: val.is_italic,
            baseline_y: val.baseline_y,
        }
    }
}

impl From<HierarchyBlock> for kreuzberg::pdf::hierarchy::HierarchyBlock {
    fn from(val: HierarchyBlock) -> Self {
        Self {
            text: val.text,
            bbox: Default::default(),
            font_size: val.font_size,
            hierarchy_level: Default::default(),
        }
    }
}

impl From<kreuzberg::pdf::hierarchy::HierarchyBlock> for HierarchyBlock {
    fn from(val: kreuzberg::pdf::hierarchy::HierarchyBlock) -> Self {
        Self {
            text: val.text,
            bbox: format!("{:?}", val.bbox),
            font_size: val.font_size,
            hierarchy_level: format!("{:?}", val.hierarchy_level),
        }
    }
}

impl From<PdfImage> for kreuzberg::pdf::PdfImage {
    fn from(val: PdfImage) -> Self {
        Self {
            page_number: val.page_number as usize,
            image_index: val.image_index as usize,
            width: val.width,
            height: val.height,
            color_space: val.color_space,
            bits_per_component: val.bits_per_component,
            filters: val.filters,
            data: val.data.into(),
            decoded_format: val.decoded_format,
        }
    }
}

impl From<kreuzberg::pdf::PdfImage> for PdfImage {
    fn from(val: kreuzberg::pdf::PdfImage) -> Self {
        Self {
            page_number: val.page_number as i64,
            image_index: val.image_index as i64,
            width: val.width,
            height: val.height,
            color_space: val.color_space,
            bits_per_component: val.bits_per_component,
            filters: val.filters,
            data: val.data.to_vec(),
            decoded_format: val.decoded_format,
        }
    }
}

impl From<kreuzberg::pdf::layout_runner::PageLayoutResult> for PageLayoutResult {
    fn from(val: kreuzberg::pdf::layout_runner::PageLayoutResult) -> Self {
        Self {
            page_index: val.page_index as i64,
            regions: val.regions.iter().map(|i| format!("{:?}", i)).collect(),
            page_width_pts: val.page_width_pts,
            page_height_pts: val.page_height_pts,
            render_width_px: val.render_width_px,
            render_height_px: val.render_height_px,
        }
    }
}

impl From<kreuzberg::pdf::layout_runner::PageTiming> for PageTiming {
    fn from(val: kreuzberg::pdf::layout_runner::PageTiming) -> Self {
        Self {
            render_ms: val.render_ms,
            preprocess_ms: val.preprocess_ms,
            onnx_ms: val.onnx_ms,
            inference_ms: val.inference_ms,
            postprocess_ms: val.postprocess_ms,
            mapping_ms: val.mapping_ms,
        }
    }
}

impl From<CommonPdfMetadata> for kreuzberg::pdf::metadata::CommonPdfMetadata {
    fn from(val: CommonPdfMetadata) -> Self {
        Self {
            title: val.title,
            subject: val.subject,
            authors: val.authors,
            keywords: val.keywords,
            created_at: val.created_at,
            modified_at: val.modified_at,
            created_by: val.created_by,
        }
    }
}

impl From<kreuzberg::pdf::metadata::CommonPdfMetadata> for CommonPdfMetadata {
    fn from(val: kreuzberg::pdf::metadata::CommonPdfMetadata) -> Self {
        Self {
            title: val.title,
            subject: val.subject,
            authors: val.authors,
            keywords: val.keywords,
            created_at: val.created_at,
            modified_at: val.modified_at,
            created_by: val.created_by,
        }
    }
}

/// Convert a `kreuzberg::error::KreuzbergError` error to a PHP exception.
#[allow(dead_code)]
fn kreuzberg_error_to_php_err(e: kreuzberg::error::KreuzbergError) -> ext_php_rs::exception::PhpException {
    let msg = e.to_string();
    #[allow(unreachable_patterns)]
    match &e {
        kreuzberg::error::KreuzbergError::Io(..) => {
            ext_php_rs::exception::PhpException::default(format!("[Io] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Parsing { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Parsing] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Ocr { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Ocr] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Validation { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Validation] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Cache { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Cache] {}", msg))
        }
        kreuzberg::error::KreuzbergError::ImageProcessing { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[ImageProcessing] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Serialization { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Serialization] {}", msg))
        }
        kreuzberg::error::KreuzbergError::MissingDependency(..) => {
            ext_php_rs::exception::PhpException::default(format!("[MissingDependency] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Plugin { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Plugin] {}", msg))
        }
        kreuzberg::error::KreuzbergError::LockPoisoned(..) => {
            ext_php_rs::exception::PhpException::default(format!("[LockPoisoned] {}", msg))
        }
        kreuzberg::error::KreuzbergError::UnsupportedFormat(..) => {
            ext_php_rs::exception::PhpException::default(format!("[UnsupportedFormat] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Embedding { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Embedding] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Timeout { .. } => {
            ext_php_rs::exception::PhpException::default(format!("[Timeout] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Cancelled => {
            ext_php_rs::exception::PhpException::default(format!("[Cancelled] {}", msg))
        }
        kreuzberg::error::KreuzbergError::Other(..) => {
            ext_php_rs::exception::PhpException::default(format!("[Other] {}", msg))
        }
        _ => ext_php_rs::exception::PhpException::default(msg),
    }
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .class::<AccelerationConfig>()
        .class::<ContentFilterConfig>()
        .class::<EmailConfig>()
        .class::<ExtractionConfig>()
        .class::<FileExtractionConfig>()
        .class::<ImageExtractionConfig>()
        .class::<TokenReductionOptions>()
        .class::<LanguageDetectionConfig>()
        .class::<HtmlOutputConfig>()
        .class::<LayoutDetectionConfig>()
        .class::<LlmConfig>()
        .class::<StructuredExtractionConfig>()
        .class::<OcrQualityThresholds>()
        .class::<OcrPipelineStage>()
        .class::<OcrPipelineConfig>()
        .class::<OcrConfig>()
        .class::<PageConfig>()
        .class::<PdfConfig>()
        .class::<HierarchyConfig>()
        .class::<PostProcessorConfig>()
        .class::<ChunkingConfig>()
        .class::<EmbeddingConfig>()
        .class::<TreeSitterConfig>()
        .class::<TreeSitterProcessConfig>()
        .class::<SupportedFormat>()
        .class::<ServerConfig>()
        .class::<StructuredDataResult>()
        .class::<StreamReader>()
        .class::<ImageOcrResult>()
        .class::<HtmlExtractionResult>()
        .class::<ExtractedInlineImage>()
        .class::<Drawing>()
        .class::<AnchorProperties>()
        .class::<HeaderFooter>()
        .class::<Note>()
        .class::<PageMarginsPoints>()
        .class::<StyleDefinition>()
        .class::<ResolvedStyle>()
        .class::<TableProperties>()
        .class::<XlsxAppProperties>()
        .class::<PptxAppProperties>()
        .class::<CustomProperties>()
        .class::<OdtProperties>()
        .class::<ZipBombValidator>()
        .class::<StringGrowthValidator>()
        .class::<IterationValidator>()
        .class::<DepthValidator>()
        .class::<EntityValidator>()
        .class::<TableValidator>()
        .class::<OcrFallbackDecision>()
        .class::<TokenReductionConfig>()
        .class::<PdfAnnotation>()
        .class::<DjotContent>()
        .class::<FormattedBlock>()
        .class::<InlineElement>()
        .class::<DjotImage>()
        .class::<DjotLink>()
        .class::<Footnote>()
        .class::<DocumentStructure>()
        .class::<DocumentRelationship>()
        .class::<DocumentNode>()
        .class::<GridCell>()
        .class::<TextAnnotation>()
        .class::<ExtractionResult>()
        .class::<ArchiveEntry>()
        .class::<ProcessingWarning>()
        .class::<LlmUsage>()
        .class::<Chunk>()
        .class::<HeadingContext>()
        .class::<HeadingLevel>()
        .class::<ChunkMetadata>()
        .class::<ExtractedImage>()
        .class::<ElementMetadata>()
        .class::<Element>()
        .class::<ExcelWorkbook>()
        .class::<ExcelSheet>()
        .class::<XmlExtractionResult>()
        .class::<TextExtractionResult>()
        .class::<PptxExtractionResult>()
        .class::<EmailExtractionResult>()
        .class::<EmailAttachment>()
        .class::<OcrExtractionResult>()
        .class::<OcrTable>()
        .class::<OcrTableBoundingBox>()
        .class::<ImagePreprocessingConfig>()
        .class::<TesseractConfig>()
        .class::<ImagePreprocessingMetadata>()
        .class::<Metadata>()
        .class::<ExcelMetadata>()
        .class::<EmailMetadata>()
        .class::<ArchiveMetadata>()
        .class::<XmlMetadata>()
        .class::<TextMetadata>()
        .class::<HeaderMetadata>()
        .class::<LinkMetadata>()
        .class::<ImageMetadataType>()
        .class::<StructuredData>()
        .class::<HtmlMetadata>()
        .class::<OcrMetadata>()
        .class::<ErrorMetadata>()
        .class::<PptxMetadata>()
        .class::<DocxMetadata>()
        .class::<CsvMetadata>()
        .class::<BibtexMetadata>()
        .class::<CitationMetadata>()
        .class::<YearRange>()
        .class::<FictionBookMetadata>()
        .class::<DbfMetadata>()
        .class::<DbfFieldInfo>()
        .class::<JatsMetadata>()
        .class::<ContributorRole>()
        .class::<EpubMetadata>()
        .class::<PstMetadata>()
        .class::<OcrConfidence>()
        .class::<OcrRotation>()
        .class::<OcrElement>()
        .class::<OcrElementConfig>()
        .class::<PageStructure>()
        .class::<PageBoundary>()
        .class::<PageInfo>()
        .class::<PageContent>()
        .class::<LayoutRegion>()
        .class::<PageHierarchy>()
        .class::<HierarchicalBlock>()
        .class::<Uri>()
        .class::<StringBufferPool>()
        .class::<ByteBufferPool>()
        .class::<TracingLayer>()
        .class::<ApiDoc>()
        .class::<HealthResponse>()
        .class::<InfoResponse>()
        .class::<ExtractResponse>()
        .class::<ApiState>()
        .class::<CacheStatsResponse>()
        .class::<CacheClearResponse>()
        .class::<EmbedRequest>()
        .class::<EmbedResponse>()
        .class::<ChunkRequest>()
        .class::<ChunkResponse>()
        .class::<VersionResponse>()
        .class::<DetectResponse>()
        .class::<ManifestEntryResponse>()
        .class::<ManifestResponse>()
        .class::<WarmRequest>()
        .class::<WarmResponse>()
        .class::<StructuredExtractionResponse>()
        .class::<OpenWebDocumentResponse>()
        .class::<DoclingCompatResponse>()
        .class::<ExtractFileParams>()
        .class::<ExtractBytesParams>()
        .class::<BatchExtractFilesParams>()
        .class::<DetectMimeTypeParams>()
        .class::<CacheWarmParams>()
        .class::<EmbedTextParams>()
        .class::<ExtractStructuredParams>()
        .class::<ChunkTextParams>()
        .class::<DetectedBoundary>()
        .class::<ChunkingResult>()
        .class::<MergedChunk>()
        .class::<YakeParams>()
        .class::<RakeParams>()
        .class::<KeywordConfig>()
        .class::<Keyword>()
        .class::<OcrCacheStats>()
        .class::<RecognizedTable>()
        .class::<TessdataManager>()
        .class::<PaddleOcrConfig>()
        .class::<ModelPaths>()
        .class::<OrientationResult>()
        .class::<BBox>()
        .class::<LayoutDetection>()
        .class::<DetectionResult>()
        .class::<EmbeddedFile>()
        .class::<FontSizeCluster>()
        .class::<CharData>()
        .class::<HierarchyBlock>()
        .class::<PdfImage>()
        .class::<PageLayoutResult>()
        .class::<PageTiming>()
        .class::<CommonPdfMetadata>()
        .class::<PdfUnifiedExtractionResult>()
        .class::<KreuzbergApi>()
}
