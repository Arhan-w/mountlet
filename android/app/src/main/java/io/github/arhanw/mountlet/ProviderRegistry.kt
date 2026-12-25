package io.github.arhanw.mountlet

data class ProviderSpec(
    val id: String,
    val name: String,
    val category: String,
    val categoryLabel: String,
    val protocol: String,
    val defaultEndpoint: String,
    val notes: String,
)

/** Complete 47-provider registry matching mountlet desktop 1-for-1 (all free). */
object ProviderRegistry {
    val ALL: List<ProviderSpec> = listOf(
        // Personal Cloud (13)
        ProviderSpec("google-drive", "Google Drive", "personal", "Personal Cloud", "oauth2-rest", "https://www.googleapis.com/drive/v3", "Shared Drives & shortcuts supported."),
        ProviderSpec("onedrive", "OneDrive", "personal", "Personal Cloud", "oauth2-rest", "https://graph.microsoft.com/v1.0/me/drive", "Microsoft Graph personal & family drives."),
        ProviderSpec("dropbox", "Dropbox", "personal", "Personal Cloud", "oauth2-rest", "https://api.dropboxapi.com/2", "Full read/write & team folders."),
        ProviderSpec("pcloud", "pCloud", "personal", "Personal Cloud", "webdav", "https://webdav.pcloud.com", "Direct WebDAV browsing & SAF mount."),
        ProviderSpec("mega", "MEGA", "personal", "Personal Cloud", "mega-e2ee", "https://g.api.mega.co.nz", "End-to-end encrypted cloud storage."),
        ProviderSpec("box", "Box", "personal", "Personal Cloud", "webdav", "https://dav.box.com/dav", "Box API or WebDAV endpoint."),
        ProviderSpec("yandex-disk", "Yandex Disk", "personal", "Personal Cloud", "webdav", "https://webdav.yandex.com", "Direct WebDAV with app password."),
        ProviderSpec("mailru", "Mail.ru Cloud", "personal", "Personal Cloud", "webdav", "https://webdav.cloud.mail.ru", "Direct WebDAV with app password."),
        ProviderSpec("koofr", "Koofr", "personal", "Personal Cloud", "webdav", "https://app.koofr.net/dav/Koofr", "Privacy-focused EU cloud via WebDAV."),
        ProviderSpec("ulozto", "Uloz.to", "personal", "Personal Cloud", "oauth2-rest", "https://apis.uloz.to", "Token / API key authentication."),
        ProviderSpec("opendrive", "OpenDrive", "personal", "Personal Cloud", "webdav", "https://webdav.opendrive.com", "Direct WebDAV endpoint."),
        ProviderSpec("filen", "Filen", "personal", "Personal Cloud", "filen-e2ee", "https://gateway.filen.io", "Zero-knowledge E2EE cloud storage."),
        ProviderSpec("sugarsync", "SugarSync", "personal", "Personal Cloud", "oauth2-rest", "https://api.sugarsync.com", "REST API token sync drive."),

        // Enterprise & Suite (5)
        ProviderSpec("google-workspace", "Google Workspace", "enterprise", "Enterprise & Suite", "oauth2-rest", "https://www.googleapis.com/drive/v3", "Shared Drives & domain team drives."),
        ProviderSpec("microsoft-365", "Microsoft 365", "enterprise", "Enterprise & Suite", "oauth2-rest", "https://graph.microsoft.com/v1.0/me/drive", "OneDrive for Business."),
        ProviderSpec("sharepoint", "SharePoint", "enterprise", "Enterprise & Suite", "oauth2-rest", "https://graph.microsoft.com/v1.0/sites", "Document libraries & site drives."),
        ProviderSpec("directcloud", "DirectCloud", "enterprise", "Enterprise & Suite", "webdav", "https://dav.directcloud.jp", "Enterprise WebDAV cloud."),
        ProviderSpec("sas-lsaf", "SAS LSAF", "enterprise", "Enterprise & Suite", "lsaf-webdav", "https://lsaf.example.com/lsaf/webdav/repo", "SAS Life Science Analytics Framework WebDAV."),

        // S3 & Object Storage (25)
        ProviderSpec("aws-s3", "AWS S3", "s3-object", "S3 & Object Storage", "s3", "https://s3.{region}.amazonaws.com", "Standard S3 object storage."),
        ProviderSpec("azure-blob", "Azure Blob Storage", "s3-object", "S3 & Object Storage", "azure-blob", "https://{account}.blob.core.windows.net", "Account key or SAS token."),
        ProviderSpec("gcp-storage", "GCP Cloud Storage", "s3-object", "S3 & Object Storage", "s3", "https://storage.googleapis.com", "GCS / S3 HMAC interoperability."),
        ProviderSpec("alibaba-oss", "Alibaba Cloud OSS", "s3-object", "S3 & Object Storage", "s3", "https://oss-{region}.aliyuncs.com", "S3-compatible Alibaba OSS."),
        ProviderSpec("backblaze-b2", "Backblaze B2", "s3-object", "S3 & Object Storage", "s3", "https://s3.{region}.backblazeb2.com", "B2 S3-compatible endpoint."),
        ProviderSpec("cloudflare-r2", "Cloudflare R2", "s3-object", "S3 & Object Storage", "s3", "https://{account}.r2.cloudflarestorage.com", "Zero-egress S3-compatible storage."),
        ProviderSpec("digitalocean-spaces", "DigitalOcean Spaces", "s3-object", "S3 & Object Storage", "s3", "https://{region}.digitaloceanspaces.com", "S3-compatible Spaces."),
        ProviderSpec("ibm-cos", "IBM Cloud Object Storage", "s3-object", "S3 & Object Storage", "s3", "https://s3.{region}.cloud-object-storage.appdomain.cloud", "IBM COS S3 API."),
        ProviderSpec("oracle-os", "Oracle Cloud Object Storage", "s3-object", "S3 & Object Storage", "s3", "https://{namespace}.compat.objectstorage.{region}.oraclecloud.com", "Oracle S3 Compatibility API."),
        ProviderSpec("idrive-e2", "IDrive e2", "s3-object", "S3 & Object Storage", "s3", "https://{region}.idrivee2.com", "Hot S3-compatible object storage."),
        ProviderSpec("wasabi", "Wasabi", "s3-object", "S3 & Object Storage", "s3", "https://s3.{region}.wasabisys.com", "Hot S3-compatible storage."),
        ProviderSpec("cloudian", "Cloudian", "s3-object", "S3 & Object Storage", "s3", "https://s3.cloudian.local", "Self-hosted HyperStore S3."),
        ProviderSpec("minio", "MinIO", "s3-object", "S3 & Object Storage", "s3", "http://127.0.0.1:9000", "Self-hosted high-speed S3."),
        ProviderSpec("tencent-cos", "Tencent Cloud COS", "s3-object", "S3 & Object Storage", "s3", "https://cos.{region}.myqcloud.com", "S3-compatible Tencent COS."),
        ProviderSpec("ncp", "NCP Object Storage", "s3-object", "S3 & Object Storage", "s3", "https://kr.object.ncloudstorage.com", "Naver Cloud S3 endpoint."),
        ProviderSpec("nhn", "NHN Cloud Object Storage", "s3-object", "S3 & Object Storage", "s3", "https://kr1-api-object-storage.nhncloudservice.com", "NHN Cloud S3 storage."),
        ProviderSpec("linode", "Linode Object Storage", "s3-object", "S3 & Object Storage", "s3", "https://{region}.linodeobjects.com", "Akamai / Linode S3 storage."),
        ProviderSpec("storj", "Storj", "s3-object", "S3 & Object Storage", "s3", "https://gateway.storjshare.io", "Decentralized S3 gateway."),
        ProviderSpec("dreamhost", "DreamHost DreamObjects", "s3-object", "S3 & Object Storage", "s3", "https://objects-us-east-1.dream.io", "DreamObjects S3 API."),
        ProviderSpec("leviia", "Leviia", "s3-object", "S3 & Object Storage", "s3", "https://s3.leviia.com", "Sovereign EU S3 storage."),
        ProviderSpec("ionos", "IONOS Object Storage", "s3-object", "S3 & Object Storage", "s3", "https://s3-{region}.ionoscloud.com", "IONOS S3 storage."),
        ProviderSpec("synology-c2", "Synology C2", "s3-object", "S3 & Object Storage", "s3", "https://s3.{region}.synologyc2.net", "Synology C2 Object Storage."),
        ProviderSpec("ceph", "Ceph", "s3-object", "S3 & Object Storage", "s3", "http://ceph-rgw.local:7480", "Ceph RADOS Gateway S3."),
        ProviderSpec("mega-s4", "MEGA S4", "s3-object", "S3 & Object Storage", "s3", "https://s3.{region}.s4.mega.io", "MEGA S4 S3 storage."),
        ProviderSpec("garage", "Garage", "s3-object", "S3 & Object Storage", "s3", "http://127.0.0.1:3900", "Geo-distributed Rust S3 store."),

        // Protocols & NAS (4)
        ProviderSpec("nextcloud", "Nextcloud", "protocol", "Protocols & NAS", "webdav", "https://cloud.example.com/remote.php/dav/files/{user}", "Direct WebDAV browsing & SAF mount."),
        ProviderSpec("webdav", "WebDAV", "protocol", "Protocols & NAS", "webdav", "https://dav.example.com", "Direct PROPFIND/GET/PUT WebDAV client."),
        ProviderSpec("sftp", "SFTP", "protocol", "Protocols & NAS", "sftp", "sftp://host:22/path", "SSH/SFTP remote storage."),
        ProviderSpec("ftp", "FTP", "protocol", "Protocols & NAS", "ftp", "ftp://host:21/", "Standard RFC 959 FTP."),
    )

    fun find(id: String): ProviderSpec? = ALL.firstOrNull { it.id == id }

    fun filter(category: String, search: String): List<ProviderSpec> {
        val q = search.trim().lowercase()
        return ALL.filter { p ->
            val catOk = category == "all" || p.category == category
            val qOk = q.isEmpty() ||
                p.name.lowercase().contains(q) ||
                p.id.contains(q) ||
                p.protocol.contains(q) ||
                p.notes.lowercase().contains(q)
            catOk && qOk
        }
    }
}
