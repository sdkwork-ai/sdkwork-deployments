Map<String, dynamic>? _sdkworkAsMap(dynamic value) {
  if (value is Map<String, dynamic>) {
    return value;
  }
  if (value is Map) {
    return value.map((key, item) => MapEntry(key.toString(), item));
  }
  return null;
}

List<dynamic>? _sdkworkAsList(dynamic value) {
  return value is List ? value : null;
}

class UpdateCertificateRequest {
  final bool? autoRenew;
  final int? renewBeforeDays;
  final String? caProfile;
  final String? preferredKeyAlgorithm;

  UpdateCertificateRequest({
    this.autoRenew,
    this.renewBeforeDays,
    this.caProfile,
    this.preferredKeyAlgorithm
  });

  factory UpdateCertificateRequest.fromJson(Map<String, dynamic> json) {
    return UpdateCertificateRequest(
      autoRenew: json['autoRenew'] is bool ? json['autoRenew'] : null,
      renewBeforeDays: json['renewBeforeDays'] is int ? json['renewBeforeDays'] : null,
      caProfile: json['caProfile']?.toString(),
      preferredKeyAlgorithm: json['preferredKeyAlgorithm']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'autoRenew': autoRenew,
      'renewBeforeDays': renewBeforeDays,
      'caProfile': caProfile,
      'preferredKeyAlgorithm': preferredKeyAlgorithm,
    };
  }
}

class AcmeAccountResponse {
  final String id;
  final String tenantId;
  final String caProfile;
  final String directoryUrl;
  final String contactEmail;
  final String? externalAccountDigest;
  final String status;
  final String createdAt;
  final String updatedAt;
  final String version;
  final String ownerKind;
  final String? ownerOrganizationId;
  final String? ownerUserId;
  final bool isDefault;

  AcmeAccountResponse({
    required this.id,
    required this.tenantId,
    required this.caProfile,
    required this.directoryUrl,
    required this.contactEmail,
    this.externalAccountDigest,
    required this.status,
    required this.createdAt,
    required this.updatedAt,
    required this.version,
    required this.ownerKind,
    this.ownerOrganizationId,
    this.ownerUserId,
    required this.isDefault
  });

  factory AcmeAccountResponse.fromJson(Map<String, dynamic> json) {
    return AcmeAccountResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.id is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.tenantId is required');
        }
        return value;
      })(),
      caProfile: (() {
        final value = json['caProfile']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.caProfile is required');
        }
        return value;
      })(),
      directoryUrl: (() {
        final value = json['directoryUrl']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.directoryUrl is required');
        }
        return value;
      })(),
      contactEmail: (() {
        final value = json['contactEmail']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.contactEmail is required');
        }
        return value;
      })(),
      externalAccountDigest: json['externalAccountDigest']?.toString(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.status is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.version is required');
        }
        return value;
      })(),
      ownerKind: (() {
        final value = json['ownerKind']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountResponse.ownerKind is required');
        }
        return value;
      })(),
      ownerOrganizationId: json['ownerOrganizationId']?.toString(),
      ownerUserId: json['ownerUserId']?.toString(),
      isDefault: (() {
        final value = json['isDefault'];
        if (value is! bool) {
          throw FormatException('AcmeAccountResponse.isDefault is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'tenantId': tenantId,
      'caProfile': caProfile,
      'directoryUrl': directoryUrl,
      'contactEmail': contactEmail,
      'externalAccountDigest': externalAccountDigest,
      'status': status,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
      'ownerKind': ownerKind,
      'ownerOrganizationId': ownerOrganizationId,
      'ownerUserId': ownerUserId,
      'isDefault': isDefault,
    };
  }
}

class CreateAcmeAccountRequest {
  final String caProfile;
  final String directoryUrl;
  final String contactEmail;
  final String? externalAccountDigest;
  final String? ownerKind;
  final String? ownerOrganizationId;
  final String? ownerUserId;
  final bool? isDefault;

  CreateAcmeAccountRequest({
    required this.caProfile,
    required this.directoryUrl,
    required this.contactEmail,
    this.externalAccountDigest,
    this.ownerKind,
    this.ownerOrganizationId,
    this.ownerUserId,
    this.isDefault
  });

  factory CreateAcmeAccountRequest.fromJson(Map<String, dynamic> json) {
    return CreateAcmeAccountRequest(
      caProfile: (() {
        final value = json['caProfile']?.toString();
        if (value == null) {
          throw FormatException('CreateAcmeAccountRequest.caProfile is required');
        }
        return value;
      })(),
      directoryUrl: (() {
        final value = json['directoryUrl']?.toString();
        if (value == null) {
          throw FormatException('CreateAcmeAccountRequest.directoryUrl is required');
        }
        return value;
      })(),
      contactEmail: (() {
        final value = json['contactEmail']?.toString();
        if (value == null) {
          throw FormatException('CreateAcmeAccountRequest.contactEmail is required');
        }
        return value;
      })(),
      externalAccountDigest: json['externalAccountDigest']?.toString(),
      ownerKind: json['ownerKind']?.toString(),
      ownerOrganizationId: json['ownerOrganizationId']?.toString(),
      ownerUserId: json['ownerUserId']?.toString(),
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'caProfile': caProfile,
      'directoryUrl': directoryUrl,
      'contactEmail': contactEmail,
      'externalAccountDigest': externalAccountDigest,
      'ownerKind': ownerKind,
      'ownerOrganizationId': ownerOrganizationId,
      'ownerUserId': ownerUserId,
      'isDefault': isDefault,
    };
  }
}

class RevokeCertificateRequest {
  final String reason;

  RevokeCertificateRequest({
    required this.reason
  });

  factory RevokeCertificateRequest.fromJson(Map<String, dynamic> json) {
    return RevokeCertificateRequest(
      reason: (() {
        final value = json['reason']?.toString();
        if (value == null) {
          throw FormatException('RevokeCertificateRequest.reason is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'reason': reason,
    };
  }
}

class AcmeAccountEnvironment {
  final String? deploymentDirectoryUrl;
  final bool accountCredentialsPersisted;

  AcmeAccountEnvironment({
    this.deploymentDirectoryUrl,
    required this.accountCredentialsPersisted
  });

  factory AcmeAccountEnvironment.fromJson(Map<String, dynamic> json) {
    return AcmeAccountEnvironment(
      deploymentDirectoryUrl: json['deploymentDirectoryUrl']?.toString(),
      accountCredentialsPersisted: (() {
        final value = json['accountCredentialsPersisted'];
        if (value is! bool) {
          throw FormatException('AcmeAccountEnvironment.accountCredentialsPersisted is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'deploymentDirectoryUrl': deploymentDirectoryUrl,
      'accountCredentialsPersisted': accountCredentialsPersisted,
    };
  }
}

class RebindCertificateAccountRequest {
  final String accountId;

  RebindCertificateAccountRequest({
    required this.accountId
  });

  factory RebindCertificateAccountRequest.fromJson(Map<String, dynamic> json) {
    return RebindCertificateAccountRequest(
      accountId: (() {
        final value = json['accountId']?.toString();
        if (value == null) {
          throw FormatException('RebindCertificateAccountRequest.accountId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accountId': accountId,
    };
  }
}

class UpdateAcmeAccountRequest {
  final String? status;
  final String? contactEmail;

  UpdateAcmeAccountRequest({
    this.status,
    this.contactEmail
  });

  factory UpdateAcmeAccountRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAcmeAccountRequest(
      status: json['status']?.toString(),
      contactEmail: json['contactEmail']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'status': status,
      'contactEmail': contactEmail,
    };
  }
}

class UpdateCertificateActivationRequest {
  final bool enabled;

  UpdateCertificateActivationRequest({
    required this.enabled
  });

  factory UpdateCertificateActivationRequest.fromJson(Map<String, dynamic> json) {
    return UpdateCertificateActivationRequest(
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('UpdateCertificateActivationRequest.enabled is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'enabled': enabled,
    };
  }
}

class CertificateActivationResponse {
  final String certificateId;
  final bool enabled;
  final String? activeVersionId;
  final String updatedAt;
  final String updatedBy;

  CertificateActivationResponse({
    required this.certificateId,
    required this.enabled,
    this.activeVersionId,
    required this.updatedAt,
    required this.updatedBy
  });

  factory CertificateActivationResponse.fromJson(Map<String, dynamic> json) {
    return CertificateActivationResponse(
      certificateId: (() {
        final value = json['certificateId']?.toString();
        if (value == null) {
          throw FormatException('CertificateActivationResponse.certificateId is required');
        }
        return value;
      })(),
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('CertificateActivationResponse.enabled is required');
        }
        return value;
      })(),
      activeVersionId: json['activeVersionId']?.toString(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('CertificateActivationResponse.updatedAt is required');
        }
        return value;
      })(),
      updatedBy: (() {
        final value = json['updatedBy']?.toString();
        if (value == null) {
          throw FormatException('CertificateActivationResponse.updatedBy is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'certificateId': certificateId,
      'enabled': enabled,
      'activeVersionId': activeVersionId,
      'updatedAt': updatedAt,
      'updatedBy': updatedBy,
    };
  }
}

class UpdateTargetResponse {
  final String id;
  final String appId;
  final String platform;
  final String architecture;
  final String label;
  final bool supported;
  final bool enabled;
  final bool comingSoon;
  final String? comingSoonNote;
  final String deliveryKind;
  final String updateStandard;
  final String provider;
  final String? manifestUrl;
  final String channel;
  final List<String> allowedChannels;
  final String? currentVersion;
  final String? versionCode;
  final String? downloadUrl;
  final String? storeUrl;
  final String? minOsVersion;
  final String? sha256;
  final String? sha512;
  final String? sizeBytes;
  final String? minimumSupportedVersion;
  final bool forceUpdate;
  final bool allowPrerelease;
  final bool allowDowngrade;
  final bool requireSignature;
  final int checkIntervalMinutes;
  final int rolloutPercentage;
  final String rolloutState;
  final String? releaseNotesUrl;
  final String? publishedAt;
  final String updatedAt;
  final String version;

  UpdateTargetResponse({
    required this.id,
    required this.appId,
    required this.platform,
    required this.architecture,
    required this.label,
    required this.supported,
    required this.enabled,
    required this.comingSoon,
    this.comingSoonNote,
    required this.deliveryKind,
    required this.updateStandard,
    required this.provider,
    this.manifestUrl,
    required this.channel,
    required this.allowedChannels,
    this.currentVersion,
    this.versionCode,
    this.downloadUrl,
    this.storeUrl,
    this.minOsVersion,
    this.sha256,
    this.sha512,
    this.sizeBytes,
    this.minimumSupportedVersion,
    required this.forceUpdate,
    required this.allowPrerelease,
    required this.allowDowngrade,
    required this.requireSignature,
    required this.checkIntervalMinutes,
    required this.rolloutPercentage,
    required this.rolloutState,
    this.releaseNotesUrl,
    this.publishedAt,
    required this.updatedAt,
    required this.version
  });

  factory UpdateTargetResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.appId is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.platform is required');
        }
        return value;
      })(),
      architecture: (() {
        final value = json['architecture']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.architecture is required');
        }
        return value;
      })(),
      label: (() {
        final value = json['label']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.label is required');
        }
        return value;
      })(),
      supported: (() {
        final value = json['supported'];
        if (value is! bool) {
          throw FormatException('UpdateTargetResponse.supported is required');
        }
        return value;
      })(),
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('UpdateTargetResponse.enabled is required');
        }
        return value;
      })(),
      comingSoon: (() {
        final value = json['comingSoon'];
        if (value is! bool) {
          throw FormatException('UpdateTargetResponse.comingSoon is required');
        }
        return value;
      })(),
      comingSoonNote: json['comingSoonNote']?.toString(),
      deliveryKind: (() {
        final value = json['deliveryKind']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.deliveryKind is required');
        }
        return value;
      })(),
      updateStandard: (() {
        final value = json['updateStandard']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.updateStandard is required');
        }
        return value;
      })(),
      provider: (() {
        final value = json['provider']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.provider is required');
        }
        return value;
      })(),
      manifestUrl: json['manifestUrl']?.toString(),
      channel: (() {
        final value = json['channel']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.channel is required');
        }
        return value;
      })(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowedChannels']);
        if (list == null) {
          throw FormatException('UpdateTargetResponse.allowedChannels is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      currentVersion: json['currentVersion']?.toString(),
      versionCode: json['versionCode']?.toString(),
      downloadUrl: json['downloadUrl']?.toString(),
      storeUrl: json['storeUrl']?.toString(),
      minOsVersion: json['minOsVersion']?.toString(),
      sha256: json['sha256']?.toString(),
      sha512: json['sha512']?.toString(),
      sizeBytes: json['sizeBytes']?.toString(),
      minimumSupportedVersion: json['minimumSupportedVersion']?.toString(),
      forceUpdate: (() {
        final value = json['forceUpdate'];
        if (value is! bool) {
          throw FormatException('UpdateTargetResponse.forceUpdate is required');
        }
        return value;
      })(),
      allowPrerelease: (() {
        final value = json['allowPrerelease'];
        if (value is! bool) {
          throw FormatException('UpdateTargetResponse.allowPrerelease is required');
        }
        return value;
      })(),
      allowDowngrade: (() {
        final value = json['allowDowngrade'];
        if (value is! bool) {
          throw FormatException('UpdateTargetResponse.allowDowngrade is required');
        }
        return value;
      })(),
      requireSignature: (() {
        final value = json['requireSignature'];
        if (value is! bool) {
          throw FormatException('UpdateTargetResponse.requireSignature is required');
        }
        return value;
      })(),
      checkIntervalMinutes: (() {
        final value = json['checkIntervalMinutes'];
        if (value is! int) {
          throw FormatException('UpdateTargetResponse.checkIntervalMinutes is required');
        }
        return value;
      })(),
      rolloutPercentage: (() {
        final value = json['rolloutPercentage'];
        if (value is! int) {
          throw FormatException('UpdateTargetResponse.rolloutPercentage is required');
        }
        return value;
      })(),
      rolloutState: (() {
        final value = json['rolloutState']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.rolloutState is required');
        }
        return value;
      })(),
      releaseNotesUrl: json['releaseNotesUrl']?.toString(),
      publishedAt: json['publishedAt']?.toString(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'platform': platform,
      'architecture': architecture,
      'label': label,
      'supported': supported,
      'enabled': enabled,
      'comingSoon': comingSoon,
      'comingSoonNote': comingSoonNote,
      'deliveryKind': deliveryKind,
      'updateStandard': updateStandard,
      'provider': provider,
      'manifestUrl': manifestUrl,
      'channel': channel,
      'allowedChannels': allowedChannels.map((item) => item).toList(),
      'currentVersion': currentVersion,
      'versionCode': versionCode,
      'downloadUrl': downloadUrl,
      'storeUrl': storeUrl,
      'minOsVersion': minOsVersion,
      'sha256': sha256,
      'sha512': sha512,
      'sizeBytes': sizeBytes,
      'minimumSupportedVersion': minimumSupportedVersion,
      'forceUpdate': forceUpdate,
      'allowPrerelease': allowPrerelease,
      'allowDowngrade': allowDowngrade,
      'requireSignature': requireSignature,
      'checkIntervalMinutes': checkIntervalMinutes,
      'rolloutPercentage': rolloutPercentage,
      'rolloutState': rolloutState,
      'releaseNotesUrl': releaseNotesUrl,
      'publishedAt': publishedAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class UpdateTargetUpsertRequest {
  final String? label;
  final bool? supported;
  final bool? enabled;
  final bool? comingSoon;
  final String? comingSoonNote;
  final String? deliveryKind;
  final String? updateStandard;
  final String? provider;
  final String? manifestUrl;
  final String? channel;
  final List<String>? allowedChannels;
  final String? currentVersion;
  final String? versionCode;
  final String? downloadUrl;
  final String? storeUrl;
  final String? minOsVersion;
  final String? sha256;
  final String? sha512;
  final String? sizeBytes;
  final String? minimumSupportedVersion;
  final bool? forceUpdate;
  final bool? allowPrerelease;
  final bool? allowDowngrade;
  final bool? requireSignature;
  final int? checkIntervalMinutes;
  final int? rolloutPercentage;
  final String? releaseNotesUrl;

  UpdateTargetUpsertRequest({
    this.label,
    this.supported,
    this.enabled,
    this.comingSoon,
    this.comingSoonNote,
    this.deliveryKind,
    this.updateStandard,
    this.provider,
    this.manifestUrl,
    this.channel,
    this.allowedChannels,
    this.currentVersion,
    this.versionCode,
    this.downloadUrl,
    this.storeUrl,
    this.minOsVersion,
    this.sha256,
    this.sha512,
    this.sizeBytes,
    this.minimumSupportedVersion,
    this.forceUpdate,
    this.allowPrerelease,
    this.allowDowngrade,
    this.requireSignature,
    this.checkIntervalMinutes,
    this.rolloutPercentage,
    this.releaseNotesUrl
  });

  factory UpdateTargetUpsertRequest.fromJson(Map<String, dynamic> json) {
    return UpdateTargetUpsertRequest(
      label: json['label']?.toString(),
      supported: json['supported'] is bool ? json['supported'] : null,
      enabled: json['enabled'] is bool ? json['enabled'] : null,
      comingSoon: json['comingSoon'] is bool ? json['comingSoon'] : null,
      comingSoonNote: json['comingSoonNote']?.toString(),
      deliveryKind: json['deliveryKind']?.toString(),
      updateStandard: json['updateStandard']?.toString(),
      provider: json['provider']?.toString(),
      manifestUrl: json['manifestUrl']?.toString(),
      channel: json['channel']?.toString(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowedChannels']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      currentVersion: json['currentVersion']?.toString(),
      versionCode: json['versionCode']?.toString(),
      downloadUrl: json['downloadUrl']?.toString(),
      storeUrl: json['storeUrl']?.toString(),
      minOsVersion: json['minOsVersion']?.toString(),
      sha256: json['sha256']?.toString(),
      sha512: json['sha512']?.toString(),
      sizeBytes: json['sizeBytes']?.toString(),
      minimumSupportedVersion: json['minimumSupportedVersion']?.toString(),
      forceUpdate: json['forceUpdate'] is bool ? json['forceUpdate'] : null,
      allowPrerelease: json['allowPrerelease'] is bool ? json['allowPrerelease'] : null,
      allowDowngrade: json['allowDowngrade'] is bool ? json['allowDowngrade'] : null,
      requireSignature: json['requireSignature'] is bool ? json['requireSignature'] : null,
      checkIntervalMinutes: json['checkIntervalMinutes'] is int ? json['checkIntervalMinutes'] : null,
      rolloutPercentage: json['rolloutPercentage'] is int ? json['rolloutPercentage'] : null,
      releaseNotesUrl: json['releaseNotesUrl']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'label': label,
      'supported': supported,
      'enabled': enabled,
      'comingSoon': comingSoon,
      'comingSoonNote': comingSoonNote,
      'deliveryKind': deliveryKind,
      'updateStandard': updateStandard,
      'provider': provider,
      'manifestUrl': manifestUrl,
      'channel': channel,
      'allowedChannels': allowedChannels?.map((item) => item).toList(),
      'currentVersion': currentVersion,
      'versionCode': versionCode,
      'downloadUrl': downloadUrl,
      'storeUrl': storeUrl,
      'minOsVersion': minOsVersion,
      'sha256': sha256,
      'sha512': sha512,
      'sizeBytes': sizeBytes,
      'minimumSupportedVersion': minimumSupportedVersion,
      'forceUpdate': forceUpdate,
      'allowPrerelease': allowPrerelease,
      'allowDowngrade': allowDowngrade,
      'requireSignature': requireSignature,
      'checkIntervalMinutes': checkIntervalMinutes,
      'rolloutPercentage': rolloutPercentage,
      'releaseNotesUrl': releaseNotesUrl,
    };
  }
}

class UpdateReleaseResponse {
  final String id;
  final String version;
  final String? versionCode;
  final String channel;
  final String? releaseNotes;
  final String? releaseNotesUrl;
  final String? downloadUrl;
  final String? manifestUrl;
  final String? sha256;
  final String? sha512;
  final String? sizeBytes;
  final int rolloutPercentage;
  final String? minimumSupportedVersion;
  final bool mandatory;
  final String status;
  final String publishedAt;
  final String? publishedBy;

  UpdateReleaseResponse({
    required this.id,
    required this.version,
    this.versionCode,
    required this.channel,
    this.releaseNotes,
    this.releaseNotesUrl,
    this.downloadUrl,
    this.manifestUrl,
    this.sha256,
    this.sha512,
    this.sizeBytes,
    required this.rolloutPercentage,
    this.minimumSupportedVersion,
    required this.mandatory,
    required this.status,
    required this.publishedAt,
    this.publishedBy
  });

  factory UpdateReleaseResponse.fromJson(Map<String, dynamic> json) {
    return UpdateReleaseResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('UpdateReleaseResponse.id is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('UpdateReleaseResponse.version is required');
        }
        return value;
      })(),
      versionCode: json['versionCode']?.toString(),
      channel: (() {
        final value = json['channel']?.toString();
        if (value == null) {
          throw FormatException('UpdateReleaseResponse.channel is required');
        }
        return value;
      })(),
      releaseNotes: json['releaseNotes']?.toString(),
      releaseNotesUrl: json['releaseNotesUrl']?.toString(),
      downloadUrl: json['downloadUrl']?.toString(),
      manifestUrl: json['manifestUrl']?.toString(),
      sha256: json['sha256']?.toString(),
      sha512: json['sha512']?.toString(),
      sizeBytes: json['sizeBytes']?.toString(),
      rolloutPercentage: (() {
        final value = json['rolloutPercentage'];
        if (value is! int) {
          throw FormatException('UpdateReleaseResponse.rolloutPercentage is required');
        }
        return value;
      })(),
      minimumSupportedVersion: json['minimumSupportedVersion']?.toString(),
      mandatory: (() {
        final value = json['mandatory'];
        if (value is! bool) {
          throw FormatException('UpdateReleaseResponse.mandatory is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('UpdateReleaseResponse.status is required');
        }
        return value;
      })(),
      publishedAt: (() {
        final value = json['publishedAt']?.toString();
        if (value == null) {
          throw FormatException('UpdateReleaseResponse.publishedAt is required');
        }
        return value;
      })(),
      publishedBy: json['publishedBy']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'version': version,
      'versionCode': versionCode,
      'channel': channel,
      'releaseNotes': releaseNotes,
      'releaseNotesUrl': releaseNotesUrl,
      'downloadUrl': downloadUrl,
      'manifestUrl': manifestUrl,
      'sha256': sha256,
      'sha512': sha512,
      'sizeBytes': sizeBytes,
      'rolloutPercentage': rolloutPercentage,
      'minimumSupportedVersion': minimumSupportedVersion,
      'mandatory': mandatory,
      'status': status,
      'publishedAt': publishedAt,
      'publishedBy': publishedBy,
    };
  }
}

class UpdateReleasePublishRequest {
  final String version;
  final String? versionCode;
  final String? channel;
  final String? releaseNotes;
  final String? releaseNotesUrl;
  final String? downloadUrl;
  final String? manifestUrl;
  final String? sha256;
  final String? sha512;
  final String? sizeBytes;
  final int? rolloutPercentage;
  final String? minimumSupportedVersion;
  final bool? mandatory;

  UpdateReleasePublishRequest({
    required this.version,
    this.versionCode,
    this.channel,
    this.releaseNotes,
    this.releaseNotesUrl,
    this.downloadUrl,
    this.manifestUrl,
    this.sha256,
    this.sha512,
    this.sizeBytes,
    this.rolloutPercentage,
    this.minimumSupportedVersion,
    this.mandatory
  });

  factory UpdateReleasePublishRequest.fromJson(Map<String, dynamic> json) {
    return UpdateReleasePublishRequest(
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('UpdateReleasePublishRequest.version is required');
        }
        return value;
      })(),
      versionCode: json['versionCode']?.toString(),
      channel: json['channel']?.toString(),
      releaseNotes: json['releaseNotes']?.toString(),
      releaseNotesUrl: json['releaseNotesUrl']?.toString(),
      downloadUrl: json['downloadUrl']?.toString(),
      manifestUrl: json['manifestUrl']?.toString(),
      sha256: json['sha256']?.toString(),
      sha512: json['sha512']?.toString(),
      sizeBytes: json['sizeBytes']?.toString(),
      rolloutPercentage: json['rolloutPercentage'] is int ? json['rolloutPercentage'] : null,
      minimumSupportedVersion: json['minimumSupportedVersion']?.toString(),
      mandatory: json['mandatory'] is bool ? json['mandatory'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'version': version,
      'versionCode': versionCode,
      'channel': channel,
      'releaseNotes': releaseNotes,
      'releaseNotesUrl': releaseNotesUrl,
      'downloadUrl': downloadUrl,
      'manifestUrl': manifestUrl,
      'sha256': sha256,
      'sha512': sha512,
      'sizeBytes': sizeBytes,
      'rolloutPercentage': rolloutPercentage,
      'minimumSupportedVersion': minimumSupportedVersion,
      'mandatory': mandatory,
    };
  }
}

class UpdateReleaseRollbackRequest {
  final String? version;
  final String? releaseNotes;

  UpdateReleaseRollbackRequest({
    this.version,
    this.releaseNotes
  });

  factory UpdateReleaseRollbackRequest.fromJson(Map<String, dynamic> json) {
    return UpdateReleaseRollbackRequest(
      version: json['version']?.toString(),
      releaseNotes: json['releaseNotes']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'version': version,
      'releaseNotes': releaseNotes,
    };
  }
}

class UpdateRolloutRequest {
  final int? rolloutPercentage;
  final String? state;

  UpdateRolloutRequest({
    this.rolloutPercentage,
    this.state
  });

  factory UpdateRolloutRequest.fromJson(Map<String, dynamic> json) {
    return UpdateRolloutRequest(
      rolloutPercentage: json['rolloutPercentage'] is int ? json['rolloutPercentage'] : null,
      state: json['state']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'rolloutPercentage': rolloutPercentage,
      'state': state,
    };
  }
}

class UpdatePlatformSummaryResponse {
  final String platform;
  final int targetCount;
  final int publishedCount;
  final String? currentVersion;
  final String rolloutState;
  final int rolloutPercentage;
  final bool supported;

  UpdatePlatformSummaryResponse({
    required this.platform,
    required this.targetCount,
    required this.publishedCount,
    this.currentVersion,
    required this.rolloutState,
    required this.rolloutPercentage,
    required this.supported
  });

  factory UpdatePlatformSummaryResponse.fromJson(Map<String, dynamic> json) {
    return UpdatePlatformSummaryResponse(
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('UpdatePlatformSummaryResponse.platform is required');
        }
        return value;
      })(),
      targetCount: (() {
        final value = json['targetCount'];
        if (value is! int) {
          throw FormatException('UpdatePlatformSummaryResponse.targetCount is required');
        }
        return value;
      })(),
      publishedCount: (() {
        final value = json['publishedCount'];
        if (value is! int) {
          throw FormatException('UpdatePlatformSummaryResponse.publishedCount is required');
        }
        return value;
      })(),
      currentVersion: json['currentVersion']?.toString(),
      rolloutState: (() {
        final value = json['rolloutState']?.toString();
        if (value == null) {
          throw FormatException('UpdatePlatformSummaryResponse.rolloutState is required');
        }
        return value;
      })(),
      rolloutPercentage: (() {
        final value = json['rolloutPercentage'];
        if (value is! int) {
          throw FormatException('UpdatePlatformSummaryResponse.rolloutPercentage is required');
        }
        return value;
      })(),
      supported: (() {
        final value = json['supported'];
        if (value is! bool) {
          throw FormatException('UpdatePlatformSummaryResponse.supported is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'platform': platform,
      'targetCount': targetCount,
      'publishedCount': publishedCount,
      'currentVersion': currentVersion,
      'rolloutState': rolloutState,
      'rolloutPercentage': rolloutPercentage,
      'supported': supported,
    };
  }
}

class UpdateAppSummaryResponse {
  final String appId;
  final int targetCount;
  final int publishedCount;
  final List<String> missingPlatforms;
  final List<UpdatePlatformSummaryResponse> platforms;

  UpdateAppSummaryResponse({
    required this.appId,
    required this.targetCount,
    required this.publishedCount,
    required this.missingPlatforms,
    required this.platforms
  });

  factory UpdateAppSummaryResponse.fromJson(Map<String, dynamic> json) {
    return UpdateAppSummaryResponse(
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('UpdateAppSummaryResponse.appId is required');
        }
        return value;
      })(),
      targetCount: (() {
        final value = json['targetCount'];
        if (value is! int) {
          throw FormatException('UpdateAppSummaryResponse.targetCount is required');
        }
        return value;
      })(),
      publishedCount: (() {
        final value = json['publishedCount'];
        if (value is! int) {
          throw FormatException('UpdateAppSummaryResponse.publishedCount is required');
        }
        return value;
      })(),
      missingPlatforms: (() {
        final list = _sdkworkAsList(json['missingPlatforms']);
        if (list == null) {
          throw FormatException('UpdateAppSummaryResponse.missingPlatforms is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      platforms: (() {
        final list = _sdkworkAsList(json['platforms']);
        if (list == null) {
          throw FormatException('UpdateAppSummaryResponse.platforms is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : UpdatePlatformSummaryResponse.fromJson(map);
      })())
            .whereType<UpdatePlatformSummaryResponse>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'appId': appId,
      'targetCount': targetCount,
      'publishedCount': publishedCount,
      'missingPlatforms': missingPlatforms.map((item) => item).toList(),
      'platforms': platforms.map((item) => item.toJson()).toList(),
    };
  }
}

class UpdateTargetDocument {
  final String schemaVersion;
  final String productKey;
  final String appId;
  final String platform;
  final String architecture;
  final bool supported;
  final bool enabled;
  final bool comingSoon;
  final String? comingSoonNote;
  final String deliveryKind;
  final String updateStandard;
  final String provider;
  final String channel;
  final List<String> allowedChannels;
  final String? currentVersion;
  final String? versionCode;
  final String? releaseNotes;
  final String? releaseNotesUrl;
  final String? downloadUrl;
  final String? manifestUrl;
  final String? storeUrl;
  final String? minOsVersion;
  final String? sha256;
  final String? sizeBytes;
  final String? minimumSupportedVersion;
  final bool forceUpdate;
  final bool allowPrerelease;
  final bool allowDowngrade;
  final int checkIntervalMinutes;
  final int rolloutPercentage;
  final String rolloutState;
  final String? publishedAt;
  final String revision;

  UpdateTargetDocument({
    required this.schemaVersion,
    required this.productKey,
    required this.appId,
    required this.platform,
    required this.architecture,
    required this.supported,
    required this.enabled,
    required this.comingSoon,
    this.comingSoonNote,
    required this.deliveryKind,
    required this.updateStandard,
    required this.provider,
    required this.channel,
    required this.allowedChannels,
    this.currentVersion,
    this.versionCode,
    this.releaseNotes,
    this.releaseNotesUrl,
    this.downloadUrl,
    this.manifestUrl,
    this.storeUrl,
    this.minOsVersion,
    this.sha256,
    this.sizeBytes,
    this.minimumSupportedVersion,
    required this.forceUpdate,
    required this.allowPrerelease,
    required this.allowDowngrade,
    required this.checkIntervalMinutes,
    required this.rolloutPercentage,
    required this.rolloutState,
    this.publishedAt,
    required this.revision
  });

  factory UpdateTargetDocument.fromJson(Map<String, dynamic> json) {
    return UpdateTargetDocument(
      schemaVersion: (() {
        final value = json['schemaVersion']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.schemaVersion is required');
        }
        return value;
      })(),
      productKey: (() {
        final value = json['productKey']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.productKey is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.appId is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.platform is required');
        }
        return value;
      })(),
      architecture: (() {
        final value = json['architecture']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.architecture is required');
        }
        return value;
      })(),
      supported: (() {
        final value = json['supported'];
        if (value is! bool) {
          throw FormatException('UpdateTargetDocument.supported is required');
        }
        return value;
      })(),
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('UpdateTargetDocument.enabled is required');
        }
        return value;
      })(),
      comingSoon: (() {
        final value = json['comingSoon'];
        if (value is! bool) {
          throw FormatException('UpdateTargetDocument.comingSoon is required');
        }
        return value;
      })(),
      comingSoonNote: json['comingSoonNote']?.toString(),
      deliveryKind: (() {
        final value = json['deliveryKind']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.deliveryKind is required');
        }
        return value;
      })(),
      updateStandard: (() {
        final value = json['updateStandard']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.updateStandard is required');
        }
        return value;
      })(),
      provider: (() {
        final value = json['provider']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.provider is required');
        }
        return value;
      })(),
      channel: (() {
        final value = json['channel']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.channel is required');
        }
        return value;
      })(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowedChannels']);
        if (list == null) {
          throw FormatException('UpdateTargetDocument.allowedChannels is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      currentVersion: json['currentVersion']?.toString(),
      versionCode: json['versionCode']?.toString(),
      releaseNotes: json['releaseNotes']?.toString(),
      releaseNotesUrl: json['releaseNotesUrl']?.toString(),
      downloadUrl: json['downloadUrl']?.toString(),
      manifestUrl: json['manifestUrl']?.toString(),
      storeUrl: json['storeUrl']?.toString(),
      minOsVersion: json['minOsVersion']?.toString(),
      sha256: json['sha256']?.toString(),
      sizeBytes: json['sizeBytes']?.toString(),
      minimumSupportedVersion: json['minimumSupportedVersion']?.toString(),
      forceUpdate: (() {
        final value = json['forceUpdate'];
        if (value is! bool) {
          throw FormatException('UpdateTargetDocument.forceUpdate is required');
        }
        return value;
      })(),
      allowPrerelease: (() {
        final value = json['allowPrerelease'];
        if (value is! bool) {
          throw FormatException('UpdateTargetDocument.allowPrerelease is required');
        }
        return value;
      })(),
      allowDowngrade: (() {
        final value = json['allowDowngrade'];
        if (value is! bool) {
          throw FormatException('UpdateTargetDocument.allowDowngrade is required');
        }
        return value;
      })(),
      checkIntervalMinutes: (() {
        final value = json['checkIntervalMinutes'];
        if (value is! int) {
          throw FormatException('UpdateTargetDocument.checkIntervalMinutes is required');
        }
        return value;
      })(),
      rolloutPercentage: (() {
        final value = json['rolloutPercentage'];
        if (value is! int) {
          throw FormatException('UpdateTargetDocument.rolloutPercentage is required');
        }
        return value;
      })(),
      rolloutState: (() {
        final value = json['rolloutState']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.rolloutState is required');
        }
        return value;
      })(),
      publishedAt: json['publishedAt']?.toString(),
      revision: (() {
        final value = json['revision']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetDocument.revision is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'schemaVersion': schemaVersion,
      'productKey': productKey,
      'appId': appId,
      'platform': platform,
      'architecture': architecture,
      'supported': supported,
      'enabled': enabled,
      'comingSoon': comingSoon,
      'comingSoonNote': comingSoonNote,
      'deliveryKind': deliveryKind,
      'updateStandard': updateStandard,
      'provider': provider,
      'channel': channel,
      'allowedChannels': allowedChannels.map((item) => item).toList(),
      'currentVersion': currentVersion,
      'versionCode': versionCode,
      'releaseNotes': releaseNotes,
      'releaseNotesUrl': releaseNotesUrl,
      'downloadUrl': downloadUrl,
      'manifestUrl': manifestUrl,
      'storeUrl': storeUrl,
      'minOsVersion': minOsVersion,
      'sha256': sha256,
      'sizeBytes': sizeBytes,
      'minimumSupportedVersion': minimumSupportedVersion,
      'forceUpdate': forceUpdate,
      'allowPrerelease': allowPrerelease,
      'allowDowngrade': allowDowngrade,
      'checkIntervalMinutes': checkIntervalMinutes,
      'rolloutPercentage': rolloutPercentage,
      'rolloutState': rolloutState,
      'publishedAt': publishedAt,
      'revision': revision,
    };
  }
}

class ScaffoldCategoryResponse {
  final String id;
  final String categoryKey;
  final String? parentId;
  final String displayName;
  final String? description;
  final int sortOrder;
  final String status;
  final String createdAt;
  final String updatedAt;
  final String version;

  ScaffoldCategoryResponse({
    required this.id,
    required this.categoryKey,
    this.parentId,
    required this.displayName,
    this.description,
    required this.sortOrder,
    required this.status,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory ScaffoldCategoryResponse.fromJson(Map<String, dynamic> json) {
    return ScaffoldCategoryResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldCategoryResponse.id is required');
        }
        return value;
      })(),
      categoryKey: (() {
        final value = json['categoryKey']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldCategoryResponse.categoryKey is required');
        }
        return value;
      })(),
      parentId: json['parentId']?.toString(),
      displayName: (() {
        final value = json['displayName']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldCategoryResponse.displayName is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      sortOrder: (() {
        final value = json['sortOrder'];
        if (value is! int) {
          throw FormatException('ScaffoldCategoryResponse.sortOrder is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldCategoryResponse.status is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldCategoryResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldCategoryResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldCategoryResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'categoryKey': categoryKey,
      'parentId': parentId,
      'displayName': displayName,
      'description': description,
      'sortOrder': sortOrder,
      'status': status,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class ApplicationScaffoldScreenshot {
  final String mediaRef;
  final String? device;
  final String? caption;
  final int? sortOrder;

  ApplicationScaffoldScreenshot({
    required this.mediaRef,
    this.device,
    this.caption,
    this.sortOrder
  });

  factory ApplicationScaffoldScreenshot.fromJson(Map<String, dynamic> json) {
    return ApplicationScaffoldScreenshot(
      mediaRef: (() {
        final value = json['mediaRef']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldScreenshot.mediaRef is required');
        }
        return value;
      })(),
      device: json['device']?.toString(),
      caption: json['caption']?.toString(),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'mediaRef': mediaRef,
      'device': device,
      'caption': caption,
      'sortOrder': sortOrder,
    };
  }
}

class ApplicationScaffoldSummaryResponse {
  final String id;
  final String templateType;
  final String templateKey;
  final String displayName;
  final String summary;
  final String categoryUuid;
  final String? iconMediaRef;
  final String? coverMediaRef;
  final List<ApplicationScaffoldScreenshot>? screenshots;
  final String visibility;
  final String pricingModel;
  final String priceMinor;
  final String currency;
  final String status;
  final bool isFeatured;
  final String installCount;
  final String viewCount;
  final String? latestVersionUuid;
  final String updatedAt;
  final String version;

  ApplicationScaffoldSummaryResponse({
    required this.id,
    required this.templateType,
    required this.templateKey,
    required this.displayName,
    required this.summary,
    required this.categoryUuid,
    this.iconMediaRef,
    this.coverMediaRef,
    this.screenshots,
    required this.visibility,
    required this.pricingModel,
    required this.priceMinor,
    required this.currency,
    required this.status,
    required this.isFeatured,
    required this.installCount,
    required this.viewCount,
    this.latestVersionUuid,
    required this.updatedAt,
    required this.version
  });

  factory ApplicationScaffoldSummaryResponse.fromJson(Map<String, dynamic> json) {
    return ApplicationScaffoldSummaryResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.id is required');
        }
        return value;
      })(),
      templateType: (() {
        final value = json['templateType']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.templateType is required');
        }
        return value;
      })(),
      templateKey: (() {
        final value = json['templateKey']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.templateKey is required');
        }
        return value;
      })(),
      displayName: (() {
        final value = json['displayName']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.displayName is required');
        }
        return value;
      })(),
      summary: (() {
        final value = json['summary']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.summary is required');
        }
        return value;
      })(),
      categoryUuid: (() {
        final value = json['categoryUuid']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.categoryUuid is required');
        }
        return value;
      })(),
      iconMediaRef: json['iconMediaRef']?.toString(),
      coverMediaRef: json['coverMediaRef']?.toString(),
      screenshots: (() {
        final list = _sdkworkAsList(json['screenshots']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : ApplicationScaffoldScreenshot.fromJson(map);
      })())
            .whereType<ApplicationScaffoldScreenshot>()
            .toList();
      })(),
      visibility: (() {
        final value = json['visibility']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.visibility is required');
        }
        return value;
      })(),
      pricingModel: (() {
        final value = json['pricingModel']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.pricingModel is required');
        }
        return value;
      })(),
      priceMinor: (() {
        final value = json['priceMinor']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.priceMinor is required');
        }
        return value;
      })(),
      currency: (() {
        final value = json['currency']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.currency is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.status is required');
        }
        return value;
      })(),
      isFeatured: (() {
        final value = json['isFeatured'];
        if (value is! bool) {
          throw FormatException('ApplicationScaffoldSummaryResponse.isFeatured is required');
        }
        return value;
      })(),
      installCount: (() {
        final value = json['installCount']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.installCount is required');
        }
        return value;
      })(),
      viewCount: (() {
        final value = json['viewCount']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.viewCount is required');
        }
        return value;
      })(),
      latestVersionUuid: json['latestVersionUuid']?.toString(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldSummaryResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'templateType': templateType,
      'templateKey': templateKey,
      'displayName': displayName,
      'summary': summary,
      'categoryUuid': categoryUuid,
      'iconMediaRef': iconMediaRef,
      'coverMediaRef': coverMediaRef,
      'screenshots': screenshots?.map((item) => item.toJson()).toList(),
      'visibility': visibility,
      'pricingModel': pricingModel,
      'priceMinor': priceMinor,
      'currency': currency,
      'status': status,
      'isFeatured': isFeatured,
      'installCount': installCount,
      'viewCount': viewCount,
      'latestVersionUuid': latestVersionUuid,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class ApplicationScaffoldResponse {
  final String id;
  final String templateKey;
  final String displayName;
  final String summary;
  final String description;
  final String appUuid;
  final String templateType;
  final String categoryUuid;
  final String authorUserId;
  final String? iconMediaRef;
  final String? coverMediaRef;
  final List<ApplicationScaffoldScreenshot>? screenshots;
  final String visibility;
  final String pricingModel;
  final String priceMinor;
  final String currency;
  final String status;
  final String? reviewNote;
  final bool isFeatured;
  final String installCount;
  final String viewCount;
  final String? latestVersionUuid;
  final String createdAt;
  final String updatedAt;
  final String version;

  ApplicationScaffoldResponse({
    required this.id,
    required this.templateKey,
    required this.displayName,
    required this.summary,
    required this.description,
    required this.appUuid,
    required this.templateType,
    required this.categoryUuid,
    required this.authorUserId,
    this.iconMediaRef,
    this.coverMediaRef,
    this.screenshots,
    required this.visibility,
    required this.pricingModel,
    required this.priceMinor,
    required this.currency,
    required this.status,
    this.reviewNote,
    required this.isFeatured,
    required this.installCount,
    required this.viewCount,
    this.latestVersionUuid,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory ApplicationScaffoldResponse.fromJson(Map<String, dynamic> json) {
    return ApplicationScaffoldResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.id is required');
        }
        return value;
      })(),
      templateKey: (() {
        final value = json['templateKey']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.templateKey is required');
        }
        return value;
      })(),
      displayName: (() {
        final value = json['displayName']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.displayName is required');
        }
        return value;
      })(),
      summary: (() {
        final value = json['summary']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.summary is required');
        }
        return value;
      })(),
      description: (() {
        final value = json['description']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.description is required');
        }
        return value;
      })(),
      appUuid: (() {
        final value = json['appUuid']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.appUuid is required');
        }
        return value;
      })(),
      templateType: (() {
        final value = json['templateType']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.templateType is required');
        }
        return value;
      })(),
      categoryUuid: (() {
        final value = json['categoryUuid']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.categoryUuid is required');
        }
        return value;
      })(),
      authorUserId: (() {
        final value = json['authorUserId']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.authorUserId is required');
        }
        return value;
      })(),
      iconMediaRef: json['iconMediaRef']?.toString(),
      coverMediaRef: json['coverMediaRef']?.toString(),
      screenshots: (() {
        final list = _sdkworkAsList(json['screenshots']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : ApplicationScaffoldScreenshot.fromJson(map);
      })())
            .whereType<ApplicationScaffoldScreenshot>()
            .toList();
      })(),
      visibility: (() {
        final value = json['visibility']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.visibility is required');
        }
        return value;
      })(),
      pricingModel: (() {
        final value = json['pricingModel']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.pricingModel is required');
        }
        return value;
      })(),
      priceMinor: (() {
        final value = json['priceMinor']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.priceMinor is required');
        }
        return value;
      })(),
      currency: (() {
        final value = json['currency']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.currency is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.status is required');
        }
        return value;
      })(),
      reviewNote: json['reviewNote']?.toString(),
      isFeatured: (() {
        final value = json['isFeatured'];
        if (value is! bool) {
          throw FormatException('ApplicationScaffoldResponse.isFeatured is required');
        }
        return value;
      })(),
      installCount: (() {
        final value = json['installCount']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.installCount is required');
        }
        return value;
      })(),
      viewCount: (() {
        final value = json['viewCount']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.viewCount is required');
        }
        return value;
      })(),
      latestVersionUuid: json['latestVersionUuid']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'templateKey': templateKey,
      'displayName': displayName,
      'summary': summary,
      'description': description,
      'appUuid': appUuid,
      'templateType': templateType,
      'categoryUuid': categoryUuid,
      'authorUserId': authorUserId,
      'iconMediaRef': iconMediaRef,
      'coverMediaRef': coverMediaRef,
      'screenshots': screenshots?.map((item) => item.toJson()).toList(),
      'visibility': visibility,
      'pricingModel': pricingModel,
      'priceMinor': priceMinor,
      'currency': currency,
      'status': status,
      'reviewNote': reviewNote,
      'isFeatured': isFeatured,
      'installCount': installCount,
      'viewCount': viewCount,
      'latestVersionUuid': latestVersionUuid,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class InstallApplicationScaffoldRequest {
  final String? name;
  final String? slug;
  final String? orderId;

  InstallApplicationScaffoldRequest({
    this.name,
    this.slug,
    this.orderId
  });

  factory InstallApplicationScaffoldRequest.fromJson(Map<String, dynamic> json) {
    return InstallApplicationScaffoldRequest(
      name: json['name']?.toString(),
      slug: json['slug']?.toString(),
      orderId: json['orderId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'name': name,
      'slug': slug,
      'orderId': orderId,
    };
  }
}

class ApplicationScaffoldInstallResponse {
  final AppResponse app;
  final String scaffoldUuid;

  ApplicationScaffoldInstallResponse({
    required this.app,
    required this.scaffoldUuid
  });

  factory ApplicationScaffoldInstallResponse.fromJson(Map<String, dynamic> json) {
    return ApplicationScaffoldInstallResponse(
      app: (() {
        final map = _sdkworkAsMap(json['app']);
        if (map == null) {
          throw FormatException('ApplicationScaffoldInstallResponse.app is required');
        }
        return AppResponse.fromJson(map);
      })(),
      scaffoldUuid: (() {
        final value = json['scaffoldUuid']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldInstallResponse.scaffoldUuid is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'app': app.toJson(),
      'scaffoldUuid': scaffoldUuid,
    };
  }
}

class ApplicationScaffoldVersionResponse {
  final String id;
  final String scaffoldUuid;
  final String templateVersion;
  final String changelog;
  final String? artifactUuid;
  final String? sourceAppVersion;
  final List<String> platformTargets;
  final String packageSizeBytes;
  final String? checksumSha256;
  final String status;
  final String? publishedAt;
  final String createdAt;
  final String updatedAt;
  final String version;

  ApplicationScaffoldVersionResponse({
    required this.id,
    required this.scaffoldUuid,
    required this.templateVersion,
    required this.changelog,
    this.artifactUuid,
    this.sourceAppVersion,
    required this.platformTargets,
    required this.packageSizeBytes,
    this.checksumSha256,
    required this.status,
    this.publishedAt,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory ApplicationScaffoldVersionResponse.fromJson(Map<String, dynamic> json) {
    return ApplicationScaffoldVersionResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.id is required');
        }
        return value;
      })(),
      scaffoldUuid: (() {
        final value = json['scaffoldUuid']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.scaffoldUuid is required');
        }
        return value;
      })(),
      templateVersion: (() {
        final value = json['templateVersion']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.templateVersion is required');
        }
        return value;
      })(),
      changelog: (() {
        final value = json['changelog']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.changelog is required');
        }
        return value;
      })(),
      artifactUuid: json['artifactUuid']?.toString(),
      sourceAppVersion: json['sourceAppVersion']?.toString(),
      platformTargets: (() {
        final list = _sdkworkAsList(json['platformTargets']);
        if (list == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.platformTargets is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      packageSizeBytes: (() {
        final value = json['packageSizeBytes']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.packageSizeBytes is required');
        }
        return value;
      })(),
      checksumSha256: json['checksumSha256']?.toString(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.status is required');
        }
        return value;
      })(),
      publishedAt: json['publishedAt']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('ApplicationScaffoldVersionResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'scaffoldUuid': scaffoldUuid,
      'templateVersion': templateVersion,
      'changelog': changelog,
      'artifactUuid': artifactUuid,
      'sourceAppVersion': sourceAppVersion,
      'platformTargets': platformTargets.map((item) => item).toList(),
      'packageSizeBytes': packageSizeBytes,
      'checksumSha256': checksumSha256,
      'status': status,
      'publishedAt': publishedAt,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateApplicationScaffoldRequest {
  final String appUuid;
  final String? templateType;
  final String categoryUuid;
  final String templateKey;
  final String displayName;
  final String summary;
  final String? description;
  final String? visibility;
  final String? pricingModel;
  final String? priceMinor;
  final String? currency;
  final String? iconMediaRef;
  final String? coverMediaRef;
  final List<ApplicationScaffoldScreenshot>? screenshots;
  final CreateApplicationScaffoldVersionRequest? initialVersion;

  CreateApplicationScaffoldRequest({
    required this.appUuid,
    this.templateType,
    required this.categoryUuid,
    required this.templateKey,
    required this.displayName,
    required this.summary,
    this.description,
    this.visibility,
    this.pricingModel,
    this.priceMinor,
    this.currency,
    this.iconMediaRef,
    this.coverMediaRef,
    this.screenshots,
    this.initialVersion
  });

  factory CreateApplicationScaffoldRequest.fromJson(Map<String, dynamic> json) {
    return CreateApplicationScaffoldRequest(
      appUuid: (() {
        final value = json['appUuid']?.toString();
        if (value == null) {
          throw FormatException('CreateApplicationScaffoldRequest.appUuid is required');
        }
        return value;
      })(),
      templateType: json['templateType']?.toString(),
      categoryUuid: (() {
        final value = json['categoryUuid']?.toString();
        if (value == null) {
          throw FormatException('CreateApplicationScaffoldRequest.categoryUuid is required');
        }
        return value;
      })(),
      templateKey: (() {
        final value = json['templateKey']?.toString();
        if (value == null) {
          throw FormatException('CreateApplicationScaffoldRequest.templateKey is required');
        }
        return value;
      })(),
      displayName: (() {
        final value = json['displayName']?.toString();
        if (value == null) {
          throw FormatException('CreateApplicationScaffoldRequest.displayName is required');
        }
        return value;
      })(),
      summary: (() {
        final value = json['summary']?.toString();
        if (value == null) {
          throw FormatException('CreateApplicationScaffoldRequest.summary is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      visibility: json['visibility']?.toString(),
      pricingModel: json['pricingModel']?.toString(),
      priceMinor: json['priceMinor']?.toString(),
      currency: json['currency']?.toString(),
      iconMediaRef: json['iconMediaRef']?.toString(),
      coverMediaRef: json['coverMediaRef']?.toString(),
      screenshots: (() {
        final list = _sdkworkAsList(json['screenshots']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : ApplicationScaffoldScreenshot.fromJson(map);
      })())
            .whereType<ApplicationScaffoldScreenshot>()
            .toList();
      })(),
      initialVersion: (() {
        final map = _sdkworkAsMap(json['initialVersion']);
        return map == null ? null : CreateApplicationScaffoldVersionRequest.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'appUuid': appUuid,
      'templateType': templateType,
      'categoryUuid': categoryUuid,
      'templateKey': templateKey,
      'displayName': displayName,
      'summary': summary,
      'description': description,
      'visibility': visibility,
      'pricingModel': pricingModel,
      'priceMinor': priceMinor,
      'currency': currency,
      'iconMediaRef': iconMediaRef,
      'coverMediaRef': coverMediaRef,
      'screenshots': screenshots?.map((item) => item.toJson()).toList(),
      'initialVersion': initialVersion?.toJson(),
    };
  }
}

class UpdateApplicationScaffoldRequest {
  final String? displayName;
  final String? summary;
  final String? description;
  final String? categoryUuid;
  final String? visibility;
  final String? pricingModel;
  final String? priceMinor;
  final String? currency;
  final String? iconMediaRef;
  final String? coverMediaRef;
  final List<ApplicationScaffoldScreenshot>? screenshots;

  UpdateApplicationScaffoldRequest({
    this.displayName,
    this.summary,
    this.description,
    this.categoryUuid,
    this.visibility,
    this.pricingModel,
    this.priceMinor,
    this.currency,
    this.iconMediaRef,
    this.coverMediaRef,
    this.screenshots
  });

  factory UpdateApplicationScaffoldRequest.fromJson(Map<String, dynamic> json) {
    return UpdateApplicationScaffoldRequest(
      displayName: json['displayName']?.toString(),
      summary: json['summary']?.toString(),
      description: json['description']?.toString(),
      categoryUuid: json['categoryUuid']?.toString(),
      visibility: json['visibility']?.toString(),
      pricingModel: json['pricingModel']?.toString(),
      priceMinor: json['priceMinor']?.toString(),
      currency: json['currency']?.toString(),
      iconMediaRef: json['iconMediaRef']?.toString(),
      coverMediaRef: json['coverMediaRef']?.toString(),
      screenshots: (() {
        final list = _sdkworkAsList(json['screenshots']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : ApplicationScaffoldScreenshot.fromJson(map);
      })())
            .whereType<ApplicationScaffoldScreenshot>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'displayName': displayName,
      'summary': summary,
      'description': description,
      'categoryUuid': categoryUuid,
      'visibility': visibility,
      'pricingModel': pricingModel,
      'priceMinor': priceMinor,
      'currency': currency,
      'iconMediaRef': iconMediaRef,
      'coverMediaRef': coverMediaRef,
      'screenshots': screenshots?.map((item) => item.toJson()).toList(),
    };
  }
}

class CreateApplicationScaffoldVersionRequest {
  final String version;
  final String? changelog;
  final String? artifactUuid;
  final String? sourceAppVersion;
  final List<String>? platformTargets;
  final String? packageSizeBytes;
  final String? checksumSha256;

  CreateApplicationScaffoldVersionRequest({
    required this.version,
    this.changelog,
    this.artifactUuid,
    this.sourceAppVersion,
    this.platformTargets,
    this.packageSizeBytes,
    this.checksumSha256
  });

  factory CreateApplicationScaffoldVersionRequest.fromJson(Map<String, dynamic> json) {
    return CreateApplicationScaffoldVersionRequest(
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('CreateApplicationScaffoldVersionRequest.version is required');
        }
        return value;
      })(),
      changelog: json['changelog']?.toString(),
      artifactUuid: json['artifactUuid']?.toString(),
      sourceAppVersion: json['sourceAppVersion']?.toString(),
      platformTargets: (() {
        final list = _sdkworkAsList(json['platformTargets']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      packageSizeBytes: json['packageSizeBytes']?.toString(),
      checksumSha256: json['checksumSha256']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'version': version,
      'changelog': changelog,
      'artifactUuid': artifactUuid,
      'sourceAppVersion': sourceAppVersion,
      'platformTargets': platformTargets?.map((item) => item).toList(),
      'packageSizeBytes': packageSizeBytes,
      'checksumSha256': checksumSha256,
    };
  }
}

class ProblemDetail {
  final String type;
  final String title;
  final int status;
  final String? detail;
  final String? instance;
  final int code;
  final String traceId;
  final String? i18nKey;
  final String? locale;
  final List<FieldError>? errors;

  ProblemDetail({
    required this.type,
    required this.title,
    required this.status,
    this.detail,
    this.instance,
    required this.code,
    required this.traceId,
    this.i18nKey,
    this.locale,
    this.errors
  });

  factory ProblemDetail.fromJson(Map<String, dynamic> json) {
    return ProblemDetail(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('ProblemDetail.type is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('ProblemDetail.title is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status'];
        if (value is! int) {
          throw FormatException('ProblemDetail.status is required');
        }
        return value;
      })(),
      detail: json['detail']?.toString(),
      instance: json['instance']?.toString(),
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ProblemDetail.code is required');
        }
        return value;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ProblemDetail.traceId is required');
        }
        return value;
      })(),
      i18nKey: json['i18nKey']?.toString(),
      locale: json['locale']?.toString(),
      errors: (() {
        final list = _sdkworkAsList(json['errors']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : FieldError.fromJson(map);
      })())
            .whereType<FieldError>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'title': title,
      'status': status,
      'detail': detail,
      'instance': instance,
      'code': code,
      'traceId': traceId,
      'i18nKey': i18nKey,
      'locale': locale,
      'errors': errors?.map((item) => item.toJson()).toList(),
    };
  }
}

class UpdateAppCompositionRequest {
  final String environment;
  final String defaultVariantKey;
  final List<AppResourceDefinition> resources;
  final List<AppVariantDefinition> variants;
  final List<AppVariantRuleDefinition>? variantRules;
  final List<AppMountDefinition> mounts;
  final List<AppBindingDefinition> bindings;
  final List<AppSourceSpecDefinition>? sourceSpecs;
  final AppDeliveryPolicy? deliveryPolicy;
  final AppSecurityPolicy? securityPolicy;
  final AppRuntimeLimits? limits;
  final AppObservabilityPolicy? observabilityPolicy;

  UpdateAppCompositionRequest({
    required this.environment,
    required this.defaultVariantKey,
    required this.resources,
    required this.variants,
    this.variantRules,
    required this.mounts,
    required this.bindings,
    this.sourceSpecs,
    this.deliveryPolicy,
    this.securityPolicy,
    this.limits,
    this.observabilityPolicy
  });

  factory UpdateAppCompositionRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAppCompositionRequest(
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('UpdateAppCompositionRequest.environment is required');
        }
        return value;
      })(),
      defaultVariantKey: (() {
        final value = json['defaultVariantKey']?.toString();
        if (value == null) {
          throw FormatException('UpdateAppCompositionRequest.defaultVariantKey is required');
        }
        return value;
      })(),
      resources: (() {
        final list = _sdkworkAsList(json['resources']);
        if (list == null) {
          throw FormatException('UpdateAppCompositionRequest.resources is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppResourceDefinition.fromJson(map);
      })())
            .whereType<AppResourceDefinition>()
            .toList();
      })(),
      variants: (() {
        final list = _sdkworkAsList(json['variants']);
        if (list == null) {
          throw FormatException('UpdateAppCompositionRequest.variants is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppVariantDefinition.fromJson(map);
      })())
            .whereType<AppVariantDefinition>()
            .toList();
      })(),
      variantRules: (() {
        final list = _sdkworkAsList(json['variantRules']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppVariantRuleDefinition.fromJson(map);
      })())
            .whereType<AppVariantRuleDefinition>()
            .toList();
      })(),
      mounts: (() {
        final list = _sdkworkAsList(json['mounts']);
        if (list == null) {
          throw FormatException('UpdateAppCompositionRequest.mounts is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppMountDefinition.fromJson(map);
      })())
            .whereType<AppMountDefinition>()
            .toList();
      })(),
      bindings: (() {
        final list = _sdkworkAsList(json['bindings']);
        if (list == null) {
          throw FormatException('UpdateAppCompositionRequest.bindings is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppBindingDefinition.fromJson(map);
      })())
            .whereType<AppBindingDefinition>()
            .toList();
      })(),
      sourceSpecs: (() {
        final list = _sdkworkAsList(json['sourceSpecs']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppSourceSpecDefinition.fromJson(map);
      })())
            .whereType<AppSourceSpecDefinition>()
            .toList();
      })(),
      deliveryPolicy: (() {
        final map = _sdkworkAsMap(json['deliveryPolicy']);
        return map == null ? null : AppDeliveryPolicy.fromJson(map);
      })(),
      securityPolicy: (() {
        final map = _sdkworkAsMap(json['securityPolicy']);
        return map == null ? null : AppSecurityPolicy.fromJson(map);
      })(),
      limits: (() {
        final map = _sdkworkAsMap(json['limits']);
        return map == null ? null : AppRuntimeLimits.fromJson(map);
      })(),
      observabilityPolicy: (() {
        final map = _sdkworkAsMap(json['observabilityPolicy']);
        return map == null ? null : AppObservabilityPolicy.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'environment': environment,
      'defaultVariantKey': defaultVariantKey,
      'resources': resources.map((item) => item.toJson()).toList(),
      'variants': variants.map((item) => item.toJson()).toList(),
      'variantRules': variantRules?.map((item) => item.toJson()).toList(),
      'mounts': mounts.map((item) => item.toJson()).toList(),
      'bindings': bindings.map((item) => item.toJson()).toList(),
      'sourceSpecs': sourceSpecs?.map((item) => item.toJson()).toList(),
      'deliveryPolicy': deliveryPolicy?.toJson(),
      'securityPolicy': securityPolicy?.toJson(),
      'limits': limits?.toJson(),
      'observabilityPolicy': observabilityPolicy?.toJson(),
    };
  }
}

class AppResourceDefinition {
  final String key;
  final dynamic source;

  AppResourceDefinition({
    required this.key,
    required this.source
  });

  factory AppResourceDefinition.fromJson(Map<String, dynamic> json) {
    return AppResourceDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('AppResourceDefinition.key is required');
        }
        return value;
      })(),
      source: (() {
        final map = _sdkworkAsMap(json['source']);
        if (map == null) {
          throw FormatException('AppResourceDefinition.source is required');
        }
        return DriveDirectorySource.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'source': source.toJson(),
    };
  }
}

class DriveDirectorySource {
  final String type;
  final String websiteSpaceId;
  final dynamic root;
  final String contentMode;

  DriveDirectorySource({
    required this.type,
    required this.websiteSpaceId,
    required this.root,
    required this.contentMode
  });

  factory DriveDirectorySource.fromJson(Map<String, dynamic> json) {
    return DriveDirectorySource(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('DriveDirectorySource.type is required');
        }
        return value;
      })(),
      websiteSpaceId: (() {
        final value = json['websiteSpaceId']?.toString();
        if (value == null) {
          throw FormatException('DriveDirectorySource.websiteSpaceId is required');
        }
        return value;
      })(),
      root: (() {
        final map = _sdkworkAsMap(json['root']);
        if (map == null) {
          throw FormatException('DriveDirectorySource.root is required');
        }
        return DriveSpaceRootSelector.fromJson(map);
      })(),
      contentMode: (() {
        final value = json['contentMode']?.toString();
        if (value == null) {
          throw FormatException('DriveDirectorySource.contentMode is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'websiteSpaceId': websiteSpaceId,
      'root': root.toJson(),
      'contentMode': contentMode,
    };
  }
}

class DriveSpaceRootSelector {
  final String mode;

  DriveSpaceRootSelector({
    required this.mode
  });

  factory DriveSpaceRootSelector.fromJson(Map<String, dynamic> json) {
    return DriveSpaceRootSelector(
      mode: (() {
        final value = json['mode']?.toString();
        if (value == null) {
          throw FormatException('DriveSpaceRootSelector.mode is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'mode': mode,
    };
  }
}

class DriveFolderSelector {
  final String mode;
  final String folderNodeId;

  DriveFolderSelector({
    required this.mode,
    required this.folderNodeId
  });

  factory DriveFolderSelector.fromJson(Map<String, dynamic> json) {
    return DriveFolderSelector(
      mode: (() {
        final value = json['mode']?.toString();
        if (value == null) {
          throw FormatException('DriveFolderSelector.mode is required');
        }
        return value;
      })(),
      folderNodeId: (() {
        final value = json['folderNodeId']?.toString();
        if (value == null) {
          throw FormatException('DriveFolderSelector.folderNodeId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'mode': mode,
      'folderNodeId': folderNodeId,
    };
  }
}

class KnowledgebaseWikiSource {
  final String type;
  final String publicationUuid;

  KnowledgebaseWikiSource({
    required this.type,
    required this.publicationUuid
  });

  factory KnowledgebaseWikiSource.fromJson(Map<String, dynamic> json) {
    return KnowledgebaseWikiSource(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('KnowledgebaseWikiSource.type is required');
        }
        return value;
      })(),
      publicationUuid: (() {
        final value = json['publicationUuid']?.toString();
        if (value == null) {
          throw FormatException('KnowledgebaseWikiSource.publicationUuid is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'publicationUuid': publicationUuid,
    };
  }
}

class AppVariantDefinition {
  final String key;
  final String label;
  final String? clientClass;
  final int? priority;

  AppVariantDefinition({
    required this.key,
    required this.label,
    this.clientClass,
    this.priority
  });

  factory AppVariantDefinition.fromJson(Map<String, dynamic> json) {
    return AppVariantDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('AppVariantDefinition.key is required');
        }
        return value;
      })(),
      label: (() {
        final value = json['label']?.toString();
        if (value == null) {
          throw FormatException('AppVariantDefinition.label is required');
        }
        return value;
      })(),
      clientClass: json['clientClass']?.toString(),
      priority: json['priority'] is int ? json['priority'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'label': label,
      'clientClass': clientClass,
      'priority': priority,
    };
  }
}

class AppVariantRuleDefinition {
  final String key;
  final String targetVariantKey;
  final int priority;
  final dynamic match;

  AppVariantRuleDefinition({
    required this.key,
    required this.targetVariantKey,
    required this.priority,
    required this.match
  });

  factory AppVariantRuleDefinition.fromJson(Map<String, dynamic> json) {
    return AppVariantRuleDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('AppVariantRuleDefinition.key is required');
        }
        return value;
      })(),
      targetVariantKey: (() {
        final value = json['targetVariantKey']?.toString();
        if (value == null) {
          throw FormatException('AppVariantRuleDefinition.targetVariantKey is required');
        }
        return value;
      })(),
      priority: (() {
        final value = json['priority'];
        if (value is! int) {
          throw FormatException('AppVariantRuleDefinition.priority is required');
        }
        return value;
      })(),
      match: (() {
        final map = _sdkworkAsMap(json['match']);
        if (map == null) {
          throw FormatException('AppVariantRuleDefinition.match is required');
        }
        return PathPrefixVariantMatch.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'targetVariantKey': targetVariantKey,
      'priority': priority,
      'match': match.toJson(),
    };
  }
}

class PathPrefixVariantMatch {
  final String type;
  final String pathPrefix;

  PathPrefixVariantMatch({
    required this.type,
    required this.pathPrefix
  });

  factory PathPrefixVariantMatch.fromJson(Map<String, dynamic> json) {
    return PathPrefixVariantMatch(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('PathPrefixVariantMatch.type is required');
        }
        return value;
      })(),
      pathPrefix: (() {
        final value = json['pathPrefix']?.toString();
        if (value == null) {
          throw FormatException('PathPrefixVariantMatch.pathPrefix is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'pathPrefix': pathPrefix,
    };
  }
}

class ClientClassVariantMatch {
  final String type;
  final String clientClass;

  ClientClassVariantMatch({
    required this.type,
    required this.clientClass
  });

  factory ClientClassVariantMatch.fromJson(Map<String, dynamic> json) {
    return ClientClassVariantMatch(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('ClientClassVariantMatch.type is required');
        }
        return value;
      })(),
      clientClass: (() {
        final value = json['clientClass']?.toString();
        if (value == null) {
          throw FormatException('ClientClassVariantMatch.clientClass is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'clientClass': clientClass,
    };
  }
}

class AppMountDefinition {
  final String key;
  final String variantKey;
  final String resourceKey;
  final String pathPrefix;
  final String resourceSubpath;
  final String mode;
  final String handler;
  final List<String>? indexFiles;
  final String? spaFallback;
  final int? priority;

  AppMountDefinition({
    required this.key,
    required this.variantKey,
    required this.resourceKey,
    required this.pathPrefix,
    required this.resourceSubpath,
    required this.mode,
    required this.handler,
    this.indexFiles,
    this.spaFallback,
    this.priority
  });

  factory AppMountDefinition.fromJson(Map<String, dynamic> json) {
    return AppMountDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('AppMountDefinition.key is required');
        }
        return value;
      })(),
      variantKey: (() {
        final value = json['variantKey']?.toString();
        if (value == null) {
          throw FormatException('AppMountDefinition.variantKey is required');
        }
        return value;
      })(),
      resourceKey: (() {
        final value = json['resourceKey']?.toString();
        if (value == null) {
          throw FormatException('AppMountDefinition.resourceKey is required');
        }
        return value;
      })(),
      pathPrefix: (() {
        final value = json['pathPrefix']?.toString();
        if (value == null) {
          throw FormatException('AppMountDefinition.pathPrefix is required');
        }
        return value;
      })(),
      resourceSubpath: (() {
        final value = json['resourceSubpath']?.toString();
        if (value == null) {
          throw FormatException('AppMountDefinition.resourceSubpath is required');
        }
        return value;
      })(),
      mode: (() {
        final value = json['mode']?.toString();
        if (value == null) {
          throw FormatException('AppMountDefinition.mode is required');
        }
        return value;
      })(),
      handler: (() {
        final value = json['handler']?.toString();
        if (value == null) {
          throw FormatException('AppMountDefinition.handler is required');
        }
        return value;
      })(),
      indexFiles: (() {
        final list = _sdkworkAsList(json['indexFiles']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      spaFallback: json['spaFallback']?.toString(),
      priority: json['priority'] is int ? json['priority'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'variantKey': variantKey,
      'resourceKey': resourceKey,
      'pathPrefix': pathPrefix,
      'resourceSubpath': resourceSubpath,
      'mode': mode,
      'handler': handler,
      'indexFiles': indexFiles?.map((item) => item).toList(),
      'spaFallback': spaFallback,
      'priority': priority,
    };
  }
}

class AppBindingDefinition {
  final String key;
  final String domainId;
  final String? pathPrefix;
  final dynamic action;

  AppBindingDefinition({
    required this.key,
    required this.domainId,
    this.pathPrefix,
    required this.action
  });

  factory AppBindingDefinition.fromJson(Map<String, dynamic> json) {
    return AppBindingDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('AppBindingDefinition.key is required');
        }
        return value;
      })(),
      domainId: (() {
        final value = json['domainId']?.toString();
        if (value == null) {
          throw FormatException('AppBindingDefinition.domainId is required');
        }
        return value;
      })(),
      pathPrefix: json['pathPrefix']?.toString(),
      action: (() {
        final map = _sdkworkAsMap(json['action']);
        if (map == null) {
          throw FormatException('AppBindingDefinition.action is required');
        }
        return ServeBindingAction.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'domainId': domainId,
      'pathPrefix': pathPrefix,
      'action': action.toJson(),
    };
  }
}

class ServeBindingAction {
  final String type;
  final String? defaultVariantKey;
  final String? forcedVariantKey;

  ServeBindingAction({
    required this.type,
    this.defaultVariantKey,
    this.forcedVariantKey
  });

  factory ServeBindingAction.fromJson(Map<String, dynamic> json) {
    return ServeBindingAction(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('ServeBindingAction.type is required');
        }
        return value;
      })(),
      defaultVariantKey: json['defaultVariantKey']?.toString(),
      forcedVariantKey: json['forcedVariantKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'defaultVariantKey': defaultVariantKey,
      'forcedVariantKey': forcedVariantKey,
    };
  }
}

class RedirectBindingAction {
  final String type;
  final int statusCode;
  final String scheme;
  final String hostname;
  final String pathPrefix;
  final bool? preservePath;
  final bool? preserveQuery;

  RedirectBindingAction({
    required this.type,
    required this.statusCode,
    required this.scheme,
    required this.hostname,
    required this.pathPrefix,
    this.preservePath,
    this.preserveQuery
  });

  factory RedirectBindingAction.fromJson(Map<String, dynamic> json) {
    return RedirectBindingAction(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('RedirectBindingAction.type is required');
        }
        return value;
      })(),
      statusCode: (() {
        final value = json['statusCode'];
        if (value is! int) {
          throw FormatException('RedirectBindingAction.statusCode is required');
        }
        return value;
      })(),
      scheme: (() {
        final value = json['scheme']?.toString();
        if (value == null) {
          throw FormatException('RedirectBindingAction.scheme is required');
        }
        return value;
      })(),
      hostname: (() {
        final value = json['hostname']?.toString();
        if (value == null) {
          throw FormatException('RedirectBindingAction.hostname is required');
        }
        return value;
      })(),
      pathPrefix: (() {
        final value = json['pathPrefix']?.toString();
        if (value == null) {
          throw FormatException('RedirectBindingAction.pathPrefix is required');
        }
        return value;
      })(),
      preservePath: json['preservePath'] is bool ? json['preservePath'] : null,
      preserveQuery: json['preserveQuery'] is bool ? json['preserveQuery'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'statusCode': statusCode,
      'scheme': scheme,
      'hostname': hostname,
      'pathPrefix': pathPrefix,
      'preservePath': preservePath,
      'preserveQuery': preserveQuery,
    };
  }
}

class AppDeliveryPolicy {
  final int? providerTimeoutMs;
  final int? metadataCacheTtlSeconds;
  final int? negativeCacheTtlSeconds;
  final int? staleWhileRevalidateSeconds;
  final int? maximumObjectBytes;

  AppDeliveryPolicy({
    this.providerTimeoutMs,
    this.metadataCacheTtlSeconds,
    this.negativeCacheTtlSeconds,
    this.staleWhileRevalidateSeconds,
    this.maximumObjectBytes
  });

  factory AppDeliveryPolicy.fromJson(Map<String, dynamic> json) {
    return AppDeliveryPolicy(
      providerTimeoutMs: json['providerTimeoutMs'] is int ? json['providerTimeoutMs'] : null,
      metadataCacheTtlSeconds: json['metadataCacheTtlSeconds'] is int ? json['metadataCacheTtlSeconds'] : null,
      negativeCacheTtlSeconds: json['negativeCacheTtlSeconds'] is int ? json['negativeCacheTtlSeconds'] : null,
      staleWhileRevalidateSeconds: json['staleWhileRevalidateSeconds'] is int ? json['staleWhileRevalidateSeconds'] : null,
      maximumObjectBytes: json['maximumObjectBytes'] is int ? json['maximumObjectBytes'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'providerTimeoutMs': providerTimeoutMs,
      'metadataCacheTtlSeconds': metadataCacheTtlSeconds,
      'negativeCacheTtlSeconds': negativeCacheTtlSeconds,
      'staleWhileRevalidateSeconds': staleWhileRevalidateSeconds,
      'maximumObjectBytes': maximumObjectBytes,
    };
  }
}

class AppSecurityPolicy {
  final bool? forceHttps;
  final bool? denyDotFiles;
  final List<String>? deniedPathPrefixes;

  AppSecurityPolicy({
    this.forceHttps,
    this.denyDotFiles,
    this.deniedPathPrefixes
  });

  factory AppSecurityPolicy.fromJson(Map<String, dynamic> json) {
    return AppSecurityPolicy(
      forceHttps: json['forceHttps'] is bool ? json['forceHttps'] : null,
      denyDotFiles: json['denyDotFiles'] is bool ? json['denyDotFiles'] : null,
      deniedPathPrefixes: (() {
        final list = _sdkworkAsList(json['deniedPathPrefixes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'forceHttps': forceHttps,
      'denyDotFiles': denyDotFiles,
      'deniedPathPrefixes': deniedPathPrefixes?.map((item) => item).toList(),
    };
  }
}

class AppRuntimeLimits {
  final int? maximumBindings;
  final int? maximumVariants;
  final int? maximumVariantRules;
  final int? maximumResources;
  final int? maximumMounts;
  final int? maximumIndexFilesPerMount;
  final int? maximumPathBytes;
  final int? maximumPathSegments;

  AppRuntimeLimits({
    this.maximumBindings,
    this.maximumVariants,
    this.maximumVariantRules,
    this.maximumResources,
    this.maximumMounts,
    this.maximumIndexFilesPerMount,
    this.maximumPathBytes,
    this.maximumPathSegments
  });

  factory AppRuntimeLimits.fromJson(Map<String, dynamic> json) {
    return AppRuntimeLimits(
      maximumBindings: json['maximumBindings'] is int ? json['maximumBindings'] : null,
      maximumVariants: json['maximumVariants'] is int ? json['maximumVariants'] : null,
      maximumVariantRules: json['maximumVariantRules'] is int ? json['maximumVariantRules'] : null,
      maximumResources: json['maximumResources'] is int ? json['maximumResources'] : null,
      maximumMounts: json['maximumMounts'] is int ? json['maximumMounts'] : null,
      maximumIndexFilesPerMount: json['maximumIndexFilesPerMount'] is int ? json['maximumIndexFilesPerMount'] : null,
      maximumPathBytes: json['maximumPathBytes'] is int ? json['maximumPathBytes'] : null,
      maximumPathSegments: json['maximumPathSegments'] is int ? json['maximumPathSegments'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'maximumBindings': maximumBindings,
      'maximumVariants': maximumVariants,
      'maximumVariantRules': maximumVariantRules,
      'maximumResources': maximumResources,
      'maximumMounts': maximumMounts,
      'maximumIndexFilesPerMount': maximumIndexFilesPerMount,
      'maximumPathBytes': maximumPathBytes,
      'maximumPathSegments': maximumPathSegments,
    };
  }
}

class AppObservabilityPolicy {
  final bool? accessLogEnabled;
  final bool? usageMeteringEnabled;
  final int? traceSampleRatePerMille;

  AppObservabilityPolicy({
    this.accessLogEnabled,
    this.usageMeteringEnabled,
    this.traceSampleRatePerMille
  });

  factory AppObservabilityPolicy.fromJson(Map<String, dynamic> json) {
    return AppObservabilityPolicy(
      accessLogEnabled: json['accessLogEnabled'] is bool ? json['accessLogEnabled'] : null,
      usageMeteringEnabled: json['usageMeteringEnabled'] is bool ? json['usageMeteringEnabled'] : null,
      traceSampleRatePerMille: json['traceSampleRatePerMille'] is int ? json['traceSampleRatePerMille'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accessLogEnabled': accessLogEnabled,
      'usageMeteringEnabled': usageMeteringEnabled,
      'traceSampleRatePerMille': traceSampleRatePerMille,
    };
  }
}

class AppSourceSpecRoute {
  final String clientClass;
  final int preference;

  AppSourceSpecRoute({
    required this.clientClass,
    required this.preference
  });

  factory AppSourceSpecRoute.fromJson(Map<String, dynamic> json) {
    return AppSourceSpecRoute(
      clientClass: (() {
        final value = json['clientClass']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecRoute.clientClass is required');
        }
        return value;
      })(),
      preference: (() {
        final value = json['preference'];
        if (value is! int) {
          throw FormatException('AppSourceSpecRoute.preference is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'clientClass': clientClass,
      'preference': preference,
    };
  }
}

class AppSourceBindingResponse {
  final String providerType;
  final String providerResourceUuid;
  final String contractVersion;
  final String status;
  final String? updatedAt;

  AppSourceBindingResponse({
    required this.providerType,
    required this.providerResourceUuid,
    required this.contractVersion,
    required this.status,
    this.updatedAt
  });

  factory AppSourceBindingResponse.fromJson(Map<String, dynamic> json) {
    return AppSourceBindingResponse(
      providerType: (() {
        final value = json['providerType']?.toString();
        if (value == null) {
          throw FormatException('AppSourceBindingResponse.providerType is required');
        }
        return value;
      })(),
      providerResourceUuid: (() {
        final value = json['providerResourceUuid']?.toString();
        if (value == null) {
          throw FormatException('AppSourceBindingResponse.providerResourceUuid is required');
        }
        return value;
      })(),
      contractVersion: (() {
        final value = json['contractVersion']?.toString();
        if (value == null) {
          throw FormatException('AppSourceBindingResponse.contractVersion is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('AppSourceBindingResponse.status is required');
        }
        return value;
      })(),
      updatedAt: json['updatedAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'providerType': providerType,
      'providerResourceUuid': providerResourceUuid,
      'contractVersion': contractVersion,
      'status': status,
      'updatedAt': updatedAt,
    };
  }
}

class AppResourceLinkResponse {
  final String id;
  final String appId;
  final String environment;
  final String resourceKind;
  final String resourceRef;
  final String? providerCode;
  final bool isDefault;
  final String bindingStatus;
  final Map<String, dynamic> metadata;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppResourceLinkResponse({
    required this.id,
    required this.appId,
    required this.environment,
    required this.resourceKind,
    required this.resourceRef,
    this.providerCode,
    required this.isDefault,
    required this.bindingStatus,
    required this.metadata,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppResourceLinkResponse.fromJson(Map<String, dynamic> json) {
    return AppResourceLinkResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.appId is required');
        }
        return value;
      })(),
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.environment is required');
        }
        return value;
      })(),
      resourceKind: (() {
        final value = json['resourceKind']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.resourceKind is required');
        }
        return value;
      })(),
      resourceRef: (() {
        final value = json['resourceRef']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.resourceRef is required');
        }
        return value;
      })(),
      providerCode: json['providerCode']?.toString(),
      isDefault: (() {
        final value = json['isDefault'];
        if (value is! bool) {
          throw FormatException('AppResourceLinkResponse.isDefault is required');
        }
        return value;
      })(),
      bindingStatus: (() {
        final value = json['bindingStatus']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.bindingStatus is required');
        }
        return value;
      })(),
      metadata: (() {
        final map = _sdkworkAsMap(json['metadata']);
        if (map == null) {
          throw FormatException('AppResourceLinkResponse.metadata is required');
        }
        return map;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppResourceLinkResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'environment': environment,
      'resourceKind': resourceKind,
      'resourceRef': resourceRef,
      'providerCode': providerCode,
      'isDefault': isDefault,
      'bindingStatus': bindingStatus,
      'metadata': metadata,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class UpsertAppResourceLinkRequest {
  final String environment;
  final String resourceKind;
  final String resourceRef;
  final String? providerCode;
  final bool? isDefault;
  final String? bindingStatus;
  final Map<String, dynamic>? metadata;

  UpsertAppResourceLinkRequest({
    required this.environment,
    required this.resourceKind,
    required this.resourceRef,
    this.providerCode,
    this.isDefault,
    this.bindingStatus,
    this.metadata
  });

  factory UpsertAppResourceLinkRequest.fromJson(Map<String, dynamic> json) {
    return UpsertAppResourceLinkRequest(
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('UpsertAppResourceLinkRequest.environment is required');
        }
        return value;
      })(),
      resourceKind: (() {
        final value = json['resourceKind']?.toString();
        if (value == null) {
          throw FormatException('UpsertAppResourceLinkRequest.resourceKind is required');
        }
        return value;
      })(),
      resourceRef: (() {
        final value = json['resourceRef']?.toString();
        if (value == null) {
          throw FormatException('UpsertAppResourceLinkRequest.resourceRef is required');
        }
        return value;
      })(),
      providerCode: json['providerCode']?.toString(),
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null,
      bindingStatus: json['bindingStatus']?.toString(),
      metadata: _sdkworkAsMap(json['metadata'])
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'environment': environment,
      'resourceKind': resourceKind,
      'resourceRef': resourceRef,
      'providerCode': providerCode,
      'isDefault': isDefault,
      'bindingStatus': bindingStatus,
      'metadata': metadata,
    };
  }
}

class AppSourceSpecResponse {
  final String id;
  final String specKey;
  final String label;
  final String runtimeTarget;
  final String clientArchitecture;
  final List<AppSourceSpecRoute> clientClassRoutes;
  final String pathPrefix;
  final String handler;
  final List<String> indexFiles;
  final String? spaFallback;
  final bool isDefault;
  final int priority;
  final String status;
  final String sourceStatus;
  final AppSourceBindingResponse? source;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppSourceSpecResponse({
    required this.id,
    required this.specKey,
    required this.label,
    required this.runtimeTarget,
    required this.clientArchitecture,
    required this.clientClassRoutes,
    required this.pathPrefix,
    required this.handler,
    required this.indexFiles,
    this.spaFallback,
    required this.isDefault,
    required this.priority,
    required this.status,
    required this.sourceStatus,
    this.source,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppSourceSpecResponse.fromJson(Map<String, dynamic> json) {
    return AppSourceSpecResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.id is required');
        }
        return value;
      })(),
      specKey: (() {
        final value = json['specKey']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.specKey is required');
        }
        return value;
      })(),
      label: (() {
        final value = json['label']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.label is required');
        }
        return value;
      })(),
      runtimeTarget: (() {
        final value = json['runtimeTarget']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.runtimeTarget is required');
        }
        return value;
      })(),
      clientArchitecture: (() {
        final value = json['clientArchitecture']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.clientArchitecture is required');
        }
        return value;
      })(),
      clientClassRoutes: (() {
        final list = _sdkworkAsList(json['clientClassRoutes']);
        if (list == null) {
          throw FormatException('AppSourceSpecResponse.clientClassRoutes is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppSourceSpecRoute.fromJson(map);
      })())
            .whereType<AppSourceSpecRoute>()
            .toList();
      })(),
      pathPrefix: (() {
        final value = json['pathPrefix']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.pathPrefix is required');
        }
        return value;
      })(),
      handler: (() {
        final value = json['handler']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.handler is required');
        }
        return value;
      })(),
      indexFiles: (() {
        final list = _sdkworkAsList(json['indexFiles']);
        if (list == null) {
          throw FormatException('AppSourceSpecResponse.indexFiles is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      spaFallback: json['spaFallback']?.toString(),
      isDefault: (() {
        final value = json['isDefault'];
        if (value is! bool) {
          throw FormatException('AppSourceSpecResponse.isDefault is required');
        }
        return value;
      })(),
      priority: (() {
        final value = json['priority'];
        if (value is! int) {
          throw FormatException('AppSourceSpecResponse.priority is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.status is required');
        }
        return value;
      })(),
      sourceStatus: (() {
        final value = json['sourceStatus']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.sourceStatus is required');
        }
        return value;
      })(),
      source: (() {
        final map = _sdkworkAsMap(json['source']);
        return map == null ? null : AppSourceBindingResponse.fromJson(map);
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'specKey': specKey,
      'label': label,
      'runtimeTarget': runtimeTarget,
      'clientArchitecture': clientArchitecture,
      'clientClassRoutes': clientClassRoutes.map((item) => item.toJson()).toList(),
      'pathPrefix': pathPrefix,
      'handler': handler,
      'indexFiles': indexFiles.map((item) => item).toList(),
      'spaFallback': spaFallback,
      'isDefault': isDefault,
      'priority': priority,
      'status': status,
      'sourceStatus': sourceStatus,
      'source': source?.toJson(),
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class AppSourceSpecDefinition {
  final String specKey;
  final String label;
  final String? runtimeTarget;
  final String? clientArchitecture;
  final List<AppSourceSpecRoute>? clientClassRoutes;
  final String? pathPrefix;
  final String? handler;
  final List<String>? indexFiles;
  final String? spaFallback;
  final bool? isDefault;
  final int? priority;

  AppSourceSpecDefinition({
    required this.specKey,
    required this.label,
    this.runtimeTarget,
    this.clientArchitecture,
    this.clientClassRoutes,
    this.pathPrefix,
    this.handler,
    this.indexFiles,
    this.spaFallback,
    this.isDefault,
    this.priority
  });

  factory AppSourceSpecDefinition.fromJson(Map<String, dynamic> json) {
    return AppSourceSpecDefinition(
      specKey: (() {
        final value = json['specKey']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecDefinition.specKey is required');
        }
        return value;
      })(),
      label: (() {
        final value = json['label']?.toString();
        if (value == null) {
          throw FormatException('AppSourceSpecDefinition.label is required');
        }
        return value;
      })(),
      runtimeTarget: json['runtimeTarget']?.toString(),
      clientArchitecture: json['clientArchitecture']?.toString(),
      clientClassRoutes: (() {
        final list = _sdkworkAsList(json['clientClassRoutes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppSourceSpecRoute.fromJson(map);
      })())
            .whereType<AppSourceSpecRoute>()
            .toList();
      })(),
      pathPrefix: json['pathPrefix']?.toString(),
      handler: json['handler']?.toString(),
      indexFiles: (() {
        final list = _sdkworkAsList(json['indexFiles']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      spaFallback: json['spaFallback']?.toString(),
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null,
      priority: json['priority'] is int ? json['priority'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'specKey': specKey,
      'label': label,
      'runtimeTarget': runtimeTarget,
      'clientArchitecture': clientArchitecture,
      'clientClassRoutes': clientClassRoutes?.map((item) => item.toJson()).toList(),
      'pathPrefix': pathPrefix,
      'handler': handler,
      'indexFiles': indexFiles?.map((item) => item).toList(),
      'spaFallback': spaFallback,
      'isDefault': isDefault,
      'priority': priority,
    };
  }
}

class CreateAppSourceSpecRequest {
  final String environment;
  final String specKey;
  final String label;
  final String? runtimeTarget;
  final String? clientArchitecture;
  final List<AppSourceSpecRoute>? clientClassRoutes;
  final String? pathPrefix;
  final String? handler;
  final List<String>? indexFiles;
  final String? spaFallback;
  final bool? isDefault;
  final int? priority;

  CreateAppSourceSpecRequest({
    required this.environment,
    required this.specKey,
    required this.label,
    this.runtimeTarget,
    this.clientArchitecture,
    this.clientClassRoutes,
    this.pathPrefix,
    this.handler,
    this.indexFiles,
    this.spaFallback,
    this.isDefault,
    this.priority
  });

  factory CreateAppSourceSpecRequest.fromJson(Map<String, dynamic> json) {
    return CreateAppSourceSpecRequest(
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('CreateAppSourceSpecRequest.environment is required');
        }
        return value;
      })(),
      specKey: (() {
        final value = json['specKey']?.toString();
        if (value == null) {
          throw FormatException('CreateAppSourceSpecRequest.specKey is required');
        }
        return value;
      })(),
      label: (() {
        final value = json['label']?.toString();
        if (value == null) {
          throw FormatException('CreateAppSourceSpecRequest.label is required');
        }
        return value;
      })(),
      runtimeTarget: json['runtimeTarget']?.toString(),
      clientArchitecture: json['clientArchitecture']?.toString(),
      clientClassRoutes: (() {
        final list = _sdkworkAsList(json['clientClassRoutes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppSourceSpecRoute.fromJson(map);
      })())
            .whereType<AppSourceSpecRoute>()
            .toList();
      })(),
      pathPrefix: json['pathPrefix']?.toString(),
      handler: json['handler']?.toString(),
      indexFiles: (() {
        final list = _sdkworkAsList(json['indexFiles']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      spaFallback: json['spaFallback']?.toString(),
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null,
      priority: json['priority'] is int ? json['priority'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'environment': environment,
      'specKey': specKey,
      'label': label,
      'runtimeTarget': runtimeTarget,
      'clientArchitecture': clientArchitecture,
      'clientClassRoutes': clientClassRoutes?.map((item) => item.toJson()).toList(),
      'pathPrefix': pathPrefix,
      'handler': handler,
      'indexFiles': indexFiles?.map((item) => item).toList(),
      'spaFallback': spaFallback,
      'isDefault': isDefault,
      'priority': priority,
    };
  }
}

class UpdateAppSourceSpecRequest {
  final String? label;
  final String? runtimeTarget;
  final String? clientArchitecture;
  final List<AppSourceSpecRoute>? clientClassRoutes;
  final String? pathPrefix;
  final String? handler;
  final List<String>? indexFiles;
  final String? spaFallback;
  final bool? isDefault;
  final int? priority;
  final String? status;

  UpdateAppSourceSpecRequest({
    this.label,
    this.runtimeTarget,
    this.clientArchitecture,
    this.clientClassRoutes,
    this.pathPrefix,
    this.handler,
    this.indexFiles,
    this.spaFallback,
    this.isDefault,
    this.priority,
    this.status
  });

  factory UpdateAppSourceSpecRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAppSourceSpecRequest(
      label: json['label']?.toString(),
      runtimeTarget: json['runtimeTarget']?.toString(),
      clientArchitecture: json['clientArchitecture']?.toString(),
      clientClassRoutes: (() {
        final list = _sdkworkAsList(json['clientClassRoutes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppSourceSpecRoute.fromJson(map);
      })())
            .whereType<AppSourceSpecRoute>()
            .toList();
      })(),
      pathPrefix: json['pathPrefix']?.toString(),
      handler: json['handler']?.toString(),
      indexFiles: (() {
        final list = _sdkworkAsList(json['indexFiles']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      spaFallback: json['spaFallback']?.toString(),
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null,
      priority: json['priority'] is int ? json['priority'] : null,
      status: json['status']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'label': label,
      'runtimeTarget': runtimeTarget,
      'clientArchitecture': clientArchitecture,
      'clientClassRoutes': clientClassRoutes?.map((item) => item.toJson()).toList(),
      'pathPrefix': pathPrefix,
      'handler': handler,
      'indexFiles': indexFiles?.map((item) => item).toList(),
      'spaFallback': spaFallback,
      'isDefault': isDefault,
      'priority': priority,
      'status': status,
    };
  }
}

class BindAppSourceSpecSourceRequest {
  final dynamic source;

  BindAppSourceSpecSourceRequest({
    required this.source
  });

  factory BindAppSourceSpecSourceRequest.fromJson(Map<String, dynamic> json) {
    return BindAppSourceSpecSourceRequest(
      source: (() {
        final map = _sdkworkAsMap(json['source']);
        if (map == null) {
          throw FormatException('BindAppSourceSpecSourceRequest.source is required');
        }
        return DriveDirectorySource.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'source': source.toJson(),
    };
  }
}

class AppCompositionResponse {
  final String siteId;
  final String siteVersion;
  final AppRevisionResponse revision;
  final List<AppRuntimeAssignmentResponse> runtimeAssignments;

  AppCompositionResponse({
    required this.siteId,
    required this.siteVersion,
    required this.revision,
    required this.runtimeAssignments
  });

  factory AppCompositionResponse.fromJson(Map<String, dynamic> json) {
    return AppCompositionResponse(
      siteId: (() {
        final value = json['siteId']?.toString();
        if (value == null) {
          throw FormatException('AppCompositionResponse.siteId is required');
        }
        return value;
      })(),
      siteVersion: (() {
        final value = json['siteVersion']?.toString();
        if (value == null) {
          throw FormatException('AppCompositionResponse.siteVersion is required');
        }
        return value;
      })(),
      revision: (() {
        final map = _sdkworkAsMap(json['revision']);
        if (map == null) {
          throw FormatException('AppCompositionResponse.revision is required');
        }
        return AppRevisionResponse.fromJson(map);
      })(),
      runtimeAssignments: (() {
        final list = _sdkworkAsList(json['runtimeAssignments']);
        if (list == null) {
          throw FormatException('AppCompositionResponse.runtimeAssignments is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppRuntimeAssignmentResponse.fromJson(map);
      })())
            .whereType<AppRuntimeAssignmentResponse>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'siteId': siteId,
      'siteVersion': siteVersion,
      'revision': revision.toJson(),
      'runtimeAssignments': runtimeAssignments.map((item) => item.toJson()).toList(),
    };
  }
}

class AppRevisionResponse {
  final String id;
  final String number;
  final String descriptorSha256;
  final String validationStatus;

  AppRevisionResponse({
    required this.id,
    required this.number,
    required this.descriptorSha256,
    required this.validationStatus
  });

  factory AppRevisionResponse.fromJson(Map<String, dynamic> json) {
    return AppRevisionResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppRevisionResponse.id is required');
        }
        return value;
      })(),
      number: (() {
        final value = json['number']?.toString();
        if (value == null) {
          throw FormatException('AppRevisionResponse.number is required');
        }
        return value;
      })(),
      descriptorSha256: (() {
        final value = json['descriptorSha256']?.toString();
        if (value == null) {
          throw FormatException('AppRevisionResponse.descriptorSha256 is required');
        }
        return value;
      })(),
      validationStatus: (() {
        final value = json['validationStatus']?.toString();
        if (value == null) {
          throw FormatException('AppRevisionResponse.validationStatus is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'number': number,
      'descriptorSha256': descriptorSha256,
      'validationStatus': validationStatus,
    };
  }
}

class AppRuntimeAssignmentResponse {
  final String targetId;
  final String assignmentId;
  final String generation;
  final String status;

  AppRuntimeAssignmentResponse({
    required this.targetId,
    required this.assignmentId,
    required this.generation,
    required this.status
  });

  factory AppRuntimeAssignmentResponse.fromJson(Map<String, dynamic> json) {
    return AppRuntimeAssignmentResponse(
      targetId: (() {
        final value = json['targetId']?.toString();
        if (value == null) {
          throw FormatException('AppRuntimeAssignmentResponse.targetId is required');
        }
        return value;
      })(),
      assignmentId: (() {
        final value = json['assignmentId']?.toString();
        if (value == null) {
          throw FormatException('AppRuntimeAssignmentResponse.assignmentId is required');
        }
        return value;
      })(),
      generation: (() {
        final value = json['generation']?.toString();
        if (value == null) {
          throw FormatException('AppRuntimeAssignmentResponse.generation is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('AppRuntimeAssignmentResponse.status is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'targetId': targetId,
      'assignmentId': assignmentId,
      'generation': generation,
      'status': status,
    };
  }
}

class CreateDomainZoneRequest {
  final String apexHostname;
  final String? displayName;
  final String? dnsProvider;
  final String? providerZoneRef;
  final String? providerAccountId;

  CreateDomainZoneRequest({
    required this.apexHostname,
    this.displayName,
    this.dnsProvider,
    this.providerZoneRef,
    this.providerAccountId
  });

  factory CreateDomainZoneRequest.fromJson(Map<String, dynamic> json) {
    return CreateDomainZoneRequest(
      apexHostname: (() {
        final value = json['apexHostname']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainZoneRequest.apexHostname is required');
        }
        return value;
      })(),
      displayName: json['displayName']?.toString(),
      dnsProvider: json['dnsProvider']?.toString(),
      providerZoneRef: json['providerZoneRef']?.toString(),
      providerAccountId: json['providerAccountId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'apexHostname': apexHostname,
      'displayName': displayName,
      'dnsProvider': dnsProvider,
      'providerZoneRef': providerZoneRef,
      'providerAccountId': providerAccountId,
    };
  }
}

class DomainZoneFiling {
  final String? recordNumber;
  final String? entityName;
  final String? websiteName;
  final String? reviewDate;

  DomainZoneFiling({
    this.recordNumber,
    this.entityName,
    this.websiteName,
    this.reviewDate
  });

  factory DomainZoneFiling.fromJson(Map<String, dynamic> json) {
    return DomainZoneFiling(
      recordNumber: json['recordNumber']?.toString(),
      entityName: json['entityName']?.toString(),
      websiteName: json['websiteName']?.toString(),
      reviewDate: json['reviewDate']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'recordNumber': recordNumber,
      'entityName': entityName,
      'websiteName': websiteName,
      'reviewDate': reviewDate,
    };
  }
}

class DomainZonePoliceFiling {
  final String? recordNumber;
  final String? recordUrl;

  DomainZonePoliceFiling({
    this.recordNumber,
    this.recordUrl
  });

  factory DomainZonePoliceFiling.fromJson(Map<String, dynamic> json) {
    return DomainZonePoliceFiling(
      recordNumber: json['recordNumber']?.toString(),
      recordUrl: json['recordUrl']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'recordNumber': recordNumber,
      'recordUrl': recordUrl,
    };
  }
}

class UpdateDomainZoneRequest {
  final String? displayName;
  final String? dnsProvider;
  final String? providerZoneRef;
  final String? providerAccountId;
  final String? status;
  final DomainZoneFiling? filing;
  final DomainZonePoliceFiling? policeFiling;

  UpdateDomainZoneRequest({
    this.displayName,
    this.dnsProvider,
    this.providerZoneRef,
    this.providerAccountId,
    this.status,
    this.filing,
    this.policeFiling
  });

  factory UpdateDomainZoneRequest.fromJson(Map<String, dynamic> json) {
    return UpdateDomainZoneRequest(
      displayName: json['displayName']?.toString(),
      dnsProvider: json['dnsProvider']?.toString(),
      providerZoneRef: json['providerZoneRef']?.toString(),
      providerAccountId: json['providerAccountId']?.toString(),
      status: json['status']?.toString(),
      filing: (() {
        final map = _sdkworkAsMap(json['filing']);
        return map == null ? null : DomainZoneFiling.fromJson(map);
      })(),
      policeFiling: (() {
        final map = _sdkworkAsMap(json['policeFiling']);
        return map == null ? null : DomainZonePoliceFiling.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'displayName': displayName,
      'dnsProvider': dnsProvider,
      'providerZoneRef': providerZoneRef,
      'providerAccountId': providerAccountId,
      'status': status,
      'filing': filing?.toJson(),
      'policeFiling': policeFiling?.toJson(),
    };
  }
}

class DomainVerificationFileResponse {
  final String id;
  final String zoneId;
  final String hostname;
  final String? hostnameId;
  final String platform;
  final String fileName;
  final String content;
  final String createdAt;
  final String updatedAt;

  DomainVerificationFileResponse({
    required this.id,
    required this.zoneId,
    required this.hostname,
    this.hostnameId,
    required this.platform,
    required this.fileName,
    required this.content,
    required this.createdAt,
    required this.updatedAt
  });

  factory DomainVerificationFileResponse.fromJson(Map<String, dynamic> json) {
    return DomainVerificationFileResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.id is required');
        }
        return value;
      })(),
      zoneId: (() {
        final value = json['zoneId']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.zoneId is required');
        }
        return value;
      })(),
      hostname: (() {
        final value = json['hostname']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.hostname is required');
        }
        return value;
      })(),
      hostnameId: json['hostnameId']?.toString(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.platform is required');
        }
        return value;
      })(),
      fileName: (() {
        final value = json['fileName']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.fileName is required');
        }
        return value;
      })(),
      content: (() {
        final value = json['content']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.content is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileResponse.updatedAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'zoneId': zoneId,
      'hostname': hostname,
      'hostnameId': hostnameId,
      'platform': platform,
      'fileName': fileName,
      'content': content,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
    };
  }
}

class CreateDomainVerificationFileRequest {
  final String platform;
  final String fileName;
  final String content;
  final String? hostnameId;
  final String? hostname;

  CreateDomainVerificationFileRequest({
    required this.platform,
    required this.fileName,
    required this.content,
    this.hostnameId,
    this.hostname
  });

  factory CreateDomainVerificationFileRequest.fromJson(Map<String, dynamic> json) {
    return CreateDomainVerificationFileRequest(
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainVerificationFileRequest.platform is required');
        }
        return value;
      })(),
      fileName: (() {
        final value = json['fileName']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainVerificationFileRequest.fileName is required');
        }
        return value;
      })(),
      content: (() {
        final value = json['content']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainVerificationFileRequest.content is required');
        }
        return value;
      })(),
      hostnameId: json['hostnameId']?.toString(),
      hostname: json['hostname']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'platform': platform,
      'fileName': fileName,
      'content': content,
      'hostnameId': hostnameId,
      'hostname': hostname,
    };
  }
}

class DomainVerificationFileCheckResponse {
  final DomainVerificationHostScopeTxt? hostScopeTxt;
  final String? hostnameId;
  final String? hostname;
  final String? fileName;
  final String? txtRecordName;
  final String? txtRecordValue;
  final String? txtExpiresAt;
  final bool reachable;
  final bool matched;
  final int? statusCode;
  final String? scheme;
  final String? detail;
  final String checkedAt;

  DomainVerificationFileCheckResponse({
    this.hostScopeTxt,
    this.hostnameId,
    this.hostname,
    this.fileName,
    this.txtRecordName,
    this.txtRecordValue,
    this.txtExpiresAt,
    required this.reachable,
    required this.matched,
    this.statusCode,
    this.scheme,
    this.detail,
    required this.checkedAt
  });

  factory DomainVerificationFileCheckResponse.fromJson(Map<String, dynamic> json) {
    return DomainVerificationFileCheckResponse(
      hostScopeTxt: (() {
        final map = _sdkworkAsMap(json['hostScopeTxt']);
        return map == null ? null : DomainVerificationHostScopeTxt.fromJson(map);
      })(),
      hostnameId: json['hostnameId']?.toString(),
      hostname: json['hostname']?.toString(),
      fileName: json['fileName']?.toString(),
      txtRecordName: json['txtRecordName']?.toString(),
      txtRecordValue: json['txtRecordValue']?.toString(),
      txtExpiresAt: json['txtExpiresAt']?.toString(),
      reachable: (() {
        final value = json['reachable'];
        if (value is! bool) {
          throw FormatException('DomainVerificationFileCheckResponse.reachable is required');
        }
        return value;
      })(),
      matched: (() {
        final value = json['matched'];
        if (value is! bool) {
          throw FormatException('DomainVerificationFileCheckResponse.matched is required');
        }
        return value;
      })(),
      statusCode: json['statusCode'] is int ? json['statusCode'] : null,
      scheme: json['scheme']?.toString(),
      detail: json['detail']?.toString(),
      checkedAt: (() {
        final value = json['checkedAt']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationFileCheckResponse.checkedAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'hostScopeTxt': hostScopeTxt?.toJson(),
      'hostnameId': hostnameId,
      'hostname': hostname,
      'fileName': fileName,
      'txtRecordName': txtRecordName,
      'txtRecordValue': txtRecordValue,
      'txtExpiresAt': txtExpiresAt,
      'reachable': reachable,
      'matched': matched,
      'statusCode': statusCode,
      'scheme': scheme,
      'detail': detail,
      'checkedAt': checkedAt,
    };
  }
}

class DomainVerificationHostScopeTxt {
  final String recordName;
  final String recordValue;

  DomainVerificationHostScopeTxt({
    required this.recordName,
    required this.recordValue
  });

  factory DomainVerificationHostScopeTxt.fromJson(Map<String, dynamic> json) {
    return DomainVerificationHostScopeTxt(
      recordName: (() {
        final value = json['recordName']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationHostScopeTxt.recordName is required');
        }
        return value;
      })(),
      recordValue: (() {
        final value = json['recordValue']?.toString();
        if (value == null) {
          throw FormatException('DomainVerificationHostScopeTxt.recordValue is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'recordName': recordName,
      'recordValue': recordValue,
    };
  }
}

class DomainZoneResponse {
  final String id;
  final String apexHostname;
  final String scope;
  final String? displayName;
  final String? dnsProvider;
  final String? providerAccountId;
  final DomainZoneFiling? filing;
  final DomainZonePoliceFiling? policeFiling;
  final String status;
  final String hostnameCount;
  final String verifiedHostnameCount;
  final String certificateCount;
  final String bindingCount;
  final String updatedAt;
  final String version;

  DomainZoneResponse({
    required this.id,
    required this.apexHostname,
    required this.scope,
    this.displayName,
    this.dnsProvider,
    this.providerAccountId,
    this.filing,
    this.policeFiling,
    required this.status,
    required this.hostnameCount,
    required this.verifiedHostnameCount,
    required this.certificateCount,
    required this.bindingCount,
    required this.updatedAt,
    required this.version
  });

  factory DomainZoneResponse.fromJson(Map<String, dynamic> json) {
    return DomainZoneResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.id is required');
        }
        return value;
      })(),
      apexHostname: (() {
        final value = json['apexHostname']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.apexHostname is required');
        }
        return value;
      })(),
      scope: (() {
        final value = json['scope']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.scope is required');
        }
        return value;
      })(),
      displayName: json['displayName']?.toString(),
      dnsProvider: json['dnsProvider']?.toString(),
      providerAccountId: json['providerAccountId']?.toString(),
      filing: (() {
        final map = _sdkworkAsMap(json['filing']);
        return map == null ? null : DomainZoneFiling.fromJson(map);
      })(),
      policeFiling: (() {
        final map = _sdkworkAsMap(json['policeFiling']);
        return map == null ? null : DomainZonePoliceFiling.fromJson(map);
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.status is required');
        }
        return value;
      })(),
      hostnameCount: (() {
        final value = json['hostnameCount']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.hostnameCount is required');
        }
        return value;
      })(),
      verifiedHostnameCount: (() {
        final value = json['verifiedHostnameCount']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.verifiedHostnameCount is required');
        }
        return value;
      })(),
      certificateCount: (() {
        final value = json['certificateCount']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.certificateCount is required');
        }
        return value;
      })(),
      bindingCount: (() {
        final value = json['bindingCount']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.bindingCount is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('DomainZoneResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'apexHostname': apexHostname,
      'scope': scope,
      'displayName': displayName,
      'dnsProvider': dnsProvider,
      'providerAccountId': providerAccountId,
      'filing': filing?.toJson(),
      'policeFiling': policeFiling?.toJson(),
      'status': status,
      'hostnameCount': hostnameCount,
      'verifiedHostnameCount': verifiedHostnameCount,
      'certificateCount': certificateCount,
      'bindingCount': bindingCount,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CloudAccountResponse {
  final String id;
  final String accountCode;
  final String displayName;
  final String vendorCode;
  final String? dnsProvider;
  final String scopeType;
  final bool tenantGlobal;
  final String? ownerUserId;
  final bool isDefault;
  final String status;
  final bool credentialConfigured;
  final List<String>? capabilityCodes;
  final String? environment;

  CloudAccountResponse({
    required this.id,
    required this.accountCode,
    required this.displayName,
    required this.vendorCode,
    this.dnsProvider,
    required this.scopeType,
    required this.tenantGlobal,
    this.ownerUserId,
    required this.isDefault,
    required this.status,
    required this.credentialConfigured,
    this.capabilityCodes,
    this.environment
  });

  factory CloudAccountResponse.fromJson(Map<String, dynamic> json) {
    return CloudAccountResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountResponse.id is required');
        }
        return value;
      })(),
      accountCode: (() {
        final value = json['accountCode']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountResponse.accountCode is required');
        }
        return value;
      })(),
      displayName: (() {
        final value = json['displayName']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountResponse.displayName is required');
        }
        return value;
      })(),
      vendorCode: (() {
        final value = json['vendorCode']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountResponse.vendorCode is required');
        }
        return value;
      })(),
      dnsProvider: json['dnsProvider']?.toString(),
      scopeType: (() {
        final value = json['scopeType']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountResponse.scopeType is required');
        }
        return value;
      })(),
      tenantGlobal: (() {
        final value = json['tenantGlobal'];
        if (value is! bool) {
          throw FormatException('CloudAccountResponse.tenantGlobal is required');
        }
        return value;
      })(),
      ownerUserId: json['ownerUserId']?.toString(),
      isDefault: (() {
        final value = json['isDefault'];
        if (value is! bool) {
          throw FormatException('CloudAccountResponse.isDefault is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountResponse.status is required');
        }
        return value;
      })(),
      credentialConfigured: (() {
        final value = json['credentialConfigured'];
        if (value is! bool) {
          throw FormatException('CloudAccountResponse.credentialConfigured is required');
        }
        return value;
      })(),
      capabilityCodes: (() {
        final list = _sdkworkAsList(json['capabilityCodes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      environment: json['environment']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'accountCode': accountCode,
      'displayName': displayName,
      'vendorCode': vendorCode,
      'dnsProvider': dnsProvider,
      'scopeType': scopeType,
      'tenantGlobal': tenantGlobal,
      'ownerUserId': ownerUserId,
      'isDefault': isDefault,
      'status': status,
      'credentialConfigured': credentialConfigured,
      'capabilityCodes': capabilityCodes?.map((item) => item).toList(),
      'environment': environment,
    };
  }
}

class CreateCloudAccountRequest {
  final String displayName;
  final String? accountCode;
  final String dnsProvider;
  final String? scopeType;
  final String? environment;
  final bool? isDefault;
  final String? accessKeyId;
  final String secretAccessKey;
  final String? sessionToken;
  final bool? confirmsCredential;

  CreateCloudAccountRequest({
    required this.displayName,
    this.accountCode,
    required this.dnsProvider,
    this.scopeType,
    this.environment,
    this.isDefault,
    this.accessKeyId,
    required this.secretAccessKey,
    this.sessionToken,
    this.confirmsCredential
  });

  factory CreateCloudAccountRequest.fromJson(Map<String, dynamic> json) {
    return CreateCloudAccountRequest(
      displayName: (() {
        final value = json['displayName']?.toString();
        if (value == null) {
          throw FormatException('CreateCloudAccountRequest.displayName is required');
        }
        return value;
      })(),
      accountCode: json['accountCode']?.toString(),
      dnsProvider: (() {
        final value = json['dnsProvider']?.toString();
        if (value == null) {
          throw FormatException('CreateCloudAccountRequest.dnsProvider is required');
        }
        return value;
      })(),
      scopeType: json['scopeType']?.toString(),
      environment: json['environment']?.toString(),
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null,
      accessKeyId: json['accessKeyId']?.toString(),
      secretAccessKey: (() {
        final value = json['secretAccessKey']?.toString();
        if (value == null) {
          throw FormatException('CreateCloudAccountRequest.secretAccessKey is required');
        }
        return value;
      })(),
      sessionToken: json['sessionToken']?.toString(),
      confirmsCredential: json['confirmsCredential'] is bool ? json['confirmsCredential'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'displayName': displayName,
      'accountCode': accountCode,
      'dnsProvider': dnsProvider,
      'scopeType': scopeType,
      'environment': environment,
      'isDefault': isDefault,
      'accessKeyId': accessKeyId,
      'secretAccessKey': secretAccessKey,
      'sessionToken': sessionToken,
      'confirmsCredential': confirmsCredential,
    };
  }
}

class CloudAccountRegistrationResponse {
  final CloudAccountResponse account;
  final bool reused;
  final bool credentialApplied;

  CloudAccountRegistrationResponse({
    required this.account,
    required this.reused,
    required this.credentialApplied
  });

  factory CloudAccountRegistrationResponse.fromJson(Map<String, dynamic> json) {
    return CloudAccountRegistrationResponse(
      account: (() {
        final map = _sdkworkAsMap(json['account']);
        if (map == null) {
          throw FormatException('CloudAccountRegistrationResponse.account is required');
        }
        return CloudAccountResponse.fromJson(map);
      })(),
      reused: (() {
        final value = json['reused'];
        if (value is! bool) {
          throw FormatException('CloudAccountRegistrationResponse.reused is required');
        }
        return value;
      })(),
      credentialApplied: (() {
        final value = json['credentialApplied'];
        if (value is! bool) {
          throw FormatException('CloudAccountRegistrationResponse.credentialApplied is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'account': account.toJson(),
      'reused': reused,
      'credentialApplied': credentialApplied,
    };
  }
}

class CreateDomainHostnameRequest {
  final String relativeName;

  CreateDomainHostnameRequest({
    required this.relativeName
  });

  factory CreateDomainHostnameRequest.fromJson(Map<String, dynamic> json) {
    return CreateDomainHostnameRequest(
      relativeName: (() {
        final value = json['relativeName']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainHostnameRequest.relativeName is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'relativeName': relativeName,
    };
  }
}

class UpdateDomainHostnameRequest {
  final String relativeName;

  UpdateDomainHostnameRequest({
    required this.relativeName
  });

  factory UpdateDomainHostnameRequest.fromJson(Map<String, dynamic> json) {
    return UpdateDomainHostnameRequest(
      relativeName: (() {
        final value = json['relativeName']?.toString();
        if (value == null) {
          throw FormatException('UpdateDomainHostnameRequest.relativeName is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'relativeName': relativeName,
    };
  }
}

class DomainHostnameResponse {
  final String id;
  final String zoneId;
  final String hostname;
  final String relativeName;
  final String hostnameType;
  final String verificationStatus;
  final String? verifiedAt;
  final String status;
  final String certificateCount;
  final String bindingCount;
  final String createdAt;
  final String updatedAt;
  final String version;

  DomainHostnameResponse({
    required this.id,
    required this.zoneId,
    required this.hostname,
    required this.relativeName,
    required this.hostnameType,
    required this.verificationStatus,
    this.verifiedAt,
    required this.status,
    required this.certificateCount,
    required this.bindingCount,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory DomainHostnameResponse.fromJson(Map<String, dynamic> json) {
    return DomainHostnameResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.id is required');
        }
        return value;
      })(),
      zoneId: (() {
        final value = json['zoneId']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.zoneId is required');
        }
        return value;
      })(),
      hostname: (() {
        final value = json['hostname']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.hostname is required');
        }
        return value;
      })(),
      relativeName: (() {
        final value = json['relativeName']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.relativeName is required');
        }
        return value;
      })(),
      hostnameType: (() {
        final value = json['hostnameType']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.hostnameType is required');
        }
        return value;
      })(),
      verificationStatus: (() {
        final value = json['verificationStatus']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.verificationStatus is required');
        }
        return value;
      })(),
      verifiedAt: json['verifiedAt']?.toString(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.status is required');
        }
        return value;
      })(),
      certificateCount: (() {
        final value = json['certificateCount']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.certificateCount is required');
        }
        return value;
      })(),
      bindingCount: (() {
        final value = json['bindingCount']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.bindingCount is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('DomainHostnameResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'zoneId': zoneId,
      'hostname': hostname,
      'relativeName': relativeName,
      'hostnameType': hostnameType,
      'verificationStatus': verificationStatus,
      'verifiedAt': verifiedAt,
      'status': status,
      'certificateCount': certificateCount,
      'bindingCount': bindingCount,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class DomainVerifyResponse {
  final bool verified;
  final String method;
  final String? verificationId;
  final String? recordName;
  final String? recordRelativeName;
  final String? token;
  final String? expiresAt;

  DomainVerifyResponse({
    required this.verified,
    required this.method,
    this.verificationId,
    this.recordName,
    this.recordRelativeName,
    this.token,
    this.expiresAt
  });

  factory DomainVerifyResponse.fromJson(Map<String, dynamic> json) {
    return DomainVerifyResponse(
      verified: (() {
        final value = json['verified'];
        if (value is! bool) {
          throw FormatException('DomainVerifyResponse.verified is required');
        }
        return value;
      })(),
      method: (() {
        final value = json['method']?.toString();
        if (value == null) {
          throw FormatException('DomainVerifyResponse.method is required');
        }
        return value;
      })(),
      verificationId: json['verificationId']?.toString(),
      recordName: json['recordName']?.toString(),
      recordRelativeName: json['recordRelativeName']?.toString(),
      token: json['token']?.toString(),
      expiresAt: json['expiresAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'verified': verified,
      'method': method,
      'verificationId': verificationId,
      'recordName': recordName,
      'recordRelativeName': recordRelativeName,
      'token': token,
      'expiresAt': expiresAt,
    };
  }
}

class DomainDnsRecordResponse {
  final String id;
  final String recordName;
  final String host;
  final String recordType;
  final String recordValue;
  final int? ttlSeconds;
  final int? priority;
  final String? recordLine;
  final String recordStatus;
  final String? hostnameId;
  final String? txtRecordName;
  final String? txtRecordValue;
  final String? txtExpiresAt;
  final String dnsProvider;
  final String providerAccountId;
  final String? providerRecordRef;
  final String syncedAt;
  final String verificationStatus;
  final String? verifiedAt;
  final String? verificationMessage;

  DomainDnsRecordResponse({
    required this.id,
    required this.recordName,
    required this.host,
    required this.recordType,
    required this.recordValue,
    this.ttlSeconds,
    this.priority,
    this.recordLine,
    required this.recordStatus,
    this.hostnameId,
    this.txtRecordName,
    this.txtRecordValue,
    this.txtExpiresAt,
    required this.dnsProvider,
    required this.providerAccountId,
    this.providerRecordRef,
    required this.syncedAt,
    required this.verificationStatus,
    this.verifiedAt,
    this.verificationMessage
  });

  factory DomainDnsRecordResponse.fromJson(Map<String, dynamic> json) {
    return DomainDnsRecordResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.id is required');
        }
        return value;
      })(),
      recordName: (() {
        final value = json['recordName']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.recordName is required');
        }
        return value;
      })(),
      host: (() {
        final value = json['host']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.host is required');
        }
        return value;
      })(),
      recordType: (() {
        final value = json['recordType']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.recordType is required');
        }
        return value;
      })(),
      recordValue: (() {
        final value = json['recordValue']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.recordValue is required');
        }
        return value;
      })(),
      ttlSeconds: json['ttlSeconds'] is int ? json['ttlSeconds'] : null,
      priority: json['priority'] is int ? json['priority'] : null,
      recordLine: json['recordLine']?.toString(),
      recordStatus: (() {
        final value = json['recordStatus']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.recordStatus is required');
        }
        return value;
      })(),
      hostnameId: json['hostnameId']?.toString(),
      txtRecordName: json['txtRecordName']?.toString(),
      txtRecordValue: json['txtRecordValue']?.toString(),
      txtExpiresAt: json['txtExpiresAt']?.toString(),
      dnsProvider: (() {
        final value = json['dnsProvider']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.dnsProvider is required');
        }
        return value;
      })(),
      providerAccountId: (() {
        final value = json['providerAccountId']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.providerAccountId is required');
        }
        return value;
      })(),
      providerRecordRef: json['providerRecordRef']?.toString(),
      syncedAt: (() {
        final value = json['syncedAt']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.syncedAt is required');
        }
        return value;
      })(),
      verificationStatus: (() {
        final value = json['verificationStatus']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsRecordResponse.verificationStatus is required');
        }
        return value;
      })(),
      verifiedAt: json['verifiedAt']?.toString(),
      verificationMessage: json['verificationMessage']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'recordName': recordName,
      'host': host,
      'recordType': recordType,
      'recordValue': recordValue,
      'ttlSeconds': ttlSeconds,
      'priority': priority,
      'recordLine': recordLine,
      'recordStatus': recordStatus,
      'hostnameId': hostnameId,
      'txtRecordName': txtRecordName,
      'txtRecordValue': txtRecordValue,
      'txtExpiresAt': txtExpiresAt,
      'dnsProvider': dnsProvider,
      'providerAccountId': providerAccountId,
      'providerRecordRef': providerRecordRef,
      'syncedAt': syncedAt,
      'verificationStatus': verificationStatus,
      'verifiedAt': verifiedAt,
      'verificationMessage': verificationMessage,
    };
  }
}

class CreateDomainDnsRecordRequest {
  final String recordType;
  final String host;
  final String recordValue;
  final int? ttlSeconds;
  final int? priority;
  final String? recordLine;

  CreateDomainDnsRecordRequest({
    required this.recordType,
    required this.host,
    required this.recordValue,
    this.ttlSeconds,
    this.priority,
    this.recordLine
  });

  factory CreateDomainDnsRecordRequest.fromJson(Map<String, dynamic> json) {
    return CreateDomainDnsRecordRequest(
      recordType: (() {
        final value = json['recordType']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainDnsRecordRequest.recordType is required');
        }
        return value;
      })(),
      host: (() {
        final value = json['host']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainDnsRecordRequest.host is required');
        }
        return value;
      })(),
      recordValue: (() {
        final value = json['recordValue']?.toString();
        if (value == null) {
          throw FormatException('CreateDomainDnsRecordRequest.recordValue is required');
        }
        return value;
      })(),
      ttlSeconds: json['ttlSeconds'] is int ? json['ttlSeconds'] : null,
      priority: json['priority'] is int ? json['priority'] : null,
      recordLine: json['recordLine']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'recordType': recordType,
      'host': host,
      'recordValue': recordValue,
      'ttlSeconds': ttlSeconds,
      'priority': priority,
      'recordLine': recordLine,
    };
  }
}

class UpdateDomainDnsRecordRequest {
  final String recordType;
  final String host;
  final String recordValue;
  final int? ttlSeconds;
  final int? priority;
  final String? recordLine;

  UpdateDomainDnsRecordRequest({
    required this.recordType,
    required this.host,
    required this.recordValue,
    this.ttlSeconds,
    this.priority,
    this.recordLine
  });

  factory UpdateDomainDnsRecordRequest.fromJson(Map<String, dynamic> json) {
    return UpdateDomainDnsRecordRequest(
      recordType: (() {
        final value = json['recordType']?.toString();
        if (value == null) {
          throw FormatException('UpdateDomainDnsRecordRequest.recordType is required');
        }
        return value;
      })(),
      host: (() {
        final value = json['host']?.toString();
        if (value == null) {
          throw FormatException('UpdateDomainDnsRecordRequest.host is required');
        }
        return value;
      })(),
      recordValue: (() {
        final value = json['recordValue']?.toString();
        if (value == null) {
          throw FormatException('UpdateDomainDnsRecordRequest.recordValue is required');
        }
        return value;
      })(),
      ttlSeconds: json['ttlSeconds'] is int ? json['ttlSeconds'] : null,
      priority: json['priority'] is int ? json['priority'] : null,
      recordLine: json['recordLine']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'recordType': recordType,
      'host': host,
      'recordValue': recordValue,
      'ttlSeconds': ttlSeconds,
      'priority': priority,
      'recordLine': recordLine,
    };
  }
}

class DomainDnsRecordStatusRequest {
  final bool enabled;

  DomainDnsRecordStatusRequest({
    required this.enabled
  });

  factory DomainDnsRecordStatusRequest.fromJson(Map<String, dynamic> json) {
    return DomainDnsRecordStatusRequest(
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('DomainDnsRecordStatusRequest.enabled is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'enabled': enabled,
    };
  }
}

class DomainDnsSyncResponse {
  final String recordCount;
  final String syncedAt;
  final String zoneApex;
  final String dnsProvider;
  final String providerAccountId;

  DomainDnsSyncResponse({
    required this.recordCount,
    required this.syncedAt,
    required this.zoneApex,
    required this.dnsProvider,
    required this.providerAccountId
  });

  factory DomainDnsSyncResponse.fromJson(Map<String, dynamic> json) {
    return DomainDnsSyncResponse(
      recordCount: (() {
        final value = json['recordCount']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsSyncResponse.recordCount is required');
        }
        return value;
      })(),
      syncedAt: (() {
        final value = json['syncedAt']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsSyncResponse.syncedAt is required');
        }
        return value;
      })(),
      zoneApex: (() {
        final value = json['zoneApex']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsSyncResponse.zoneApex is required');
        }
        return value;
      })(),
      dnsProvider: (() {
        final value = json['dnsProvider']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsSyncResponse.dnsProvider is required');
        }
        return value;
      })(),
      providerAccountId: (() {
        final value = json['providerAccountId']?.toString();
        if (value == null) {
          throw FormatException('DomainDnsSyncResponse.providerAccountId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'recordCount': recordCount,
      'syncedAt': syncedAt,
      'zoneApex': zoneApex,
      'dnsProvider': dnsProvider,
      'providerAccountId': providerAccountId,
    };
  }
}

class EnsureDomainHostnameClaimsRequest {
  final List<String> hostnames;

  EnsureDomainHostnameClaimsRequest({
    required this.hostnames
  });

  factory EnsureDomainHostnameClaimsRequest.fromJson(Map<String, dynamic> json) {
    return EnsureDomainHostnameClaimsRequest(
      hostnames: (() {
        final list = _sdkworkAsList(json['hostnames']);
        if (list == null) {
          throw FormatException('EnsureDomainHostnameClaimsRequest.hostnames is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'hostnames': hostnames.map((item) => item).toList(),
    };
  }
}

class DomainHostnameClaimResponse {
  final DomainHostnameResponse hostname;
  final bool verified;
  final String? dnsRecordName;
  final String? dnsRecordRelativeName;
  final String? dnsRecordType;
  final String? dnsRecordValue;
  final String? expiresAt;

  DomainHostnameClaimResponse({
    required this.hostname,
    required this.verified,
    this.dnsRecordName,
    this.dnsRecordRelativeName,
    this.dnsRecordType,
    this.dnsRecordValue,
    this.expiresAt
  });

  factory DomainHostnameClaimResponse.fromJson(Map<String, dynamic> json) {
    return DomainHostnameClaimResponse(
      hostname: (() {
        final map = _sdkworkAsMap(json['hostname']);
        if (map == null) {
          throw FormatException('DomainHostnameClaimResponse.hostname is required');
        }
        return DomainHostnameResponse.fromJson(map);
      })(),
      verified: (() {
        final value = json['verified'];
        if (value is! bool) {
          throw FormatException('DomainHostnameClaimResponse.verified is required');
        }
        return value;
      })(),
      dnsRecordName: json['dnsRecordName']?.toString(),
      dnsRecordRelativeName: json['dnsRecordRelativeName']?.toString(),
      dnsRecordType: json['dnsRecordType']?.toString(),
      dnsRecordValue: json['dnsRecordValue']?.toString(),
      expiresAt: json['expiresAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'hostname': hostname.toJson(),
      'verified': verified,
      'dnsRecordName': dnsRecordName,
      'dnsRecordRelativeName': dnsRecordRelativeName,
      'dnsRecordType': dnsRecordType,
      'dnsRecordValue': dnsRecordValue,
      'expiresAt': expiresAt,
    };
  }
}

class CreateEnvVariableRequest {
  final String key;
  final String value;
  final String? environment;
  final bool? isSecret;

  CreateEnvVariableRequest({
    required this.key,
    required this.value,
    this.environment,
    this.isSecret
  });

  factory CreateEnvVariableRequest.fromJson(Map<String, dynamic> json) {
    return CreateEnvVariableRequest(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('CreateEnvVariableRequest.key is required');
        }
        return value;
      })(),
      value: (() {
        final value = json['value']?.toString();
        if (value == null) {
          throw FormatException('CreateEnvVariableRequest.value is required');
        }
        return value;
      })(),
      environment: json['environment']?.toString(),
      isSecret: json['isSecret'] is bool ? json['isSecret'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'value': value,
      'environment': environment,
      'isSecret': isSecret,
    };
  }
}

class EnvVariableResponse {
  final String? id;
  final String? key;
  final String? environment;
  final bool? isSecret;
  final String? createdAt;

  EnvVariableResponse({
    this.id,
    this.key,
    this.environment,
    this.isSecret,
    this.createdAt
  });

  factory EnvVariableResponse.fromJson(Map<String, dynamic> json) {
    return EnvVariableResponse(
      id: json['id']?.toString(),
      key: json['key']?.toString(),
      environment: json['environment']?.toString(),
      isSecret: json['isSecret'] is bool ? json['isSecret'] : null,
      createdAt: json['createdAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'key': key,
      'environment': environment,
      'isSecret': isSecret,
      'createdAt': createdAt,
    };
  }
}

class CreateCertificateRequest {
  final String certName;
  final List<String>? domainIds;
  final List<String>? requestedIdentifiers;
  final String? certificateScope;
  final String? validationMethod;
  final String? challengePresentation;
  final String? caProfile;
  final String? preferredKeyAlgorithm;
  final bool? autoRenew;
  final int? renewBeforeDays;
  final String? providerAccountId;
  final String? acmeAccountId;

  CreateCertificateRequest({
    required this.certName,
    this.domainIds,
    this.requestedIdentifiers,
    this.certificateScope,
    this.validationMethod,
    this.challengePresentation,
    this.caProfile,
    this.preferredKeyAlgorithm,
    this.autoRenew,
    this.renewBeforeDays,
    this.providerAccountId,
    this.acmeAccountId
  });

  factory CreateCertificateRequest.fromJson(Map<String, dynamic> json) {
    return CreateCertificateRequest(
      certName: (() {
        final value = json['certName']?.toString();
        if (value == null) {
          throw FormatException('CreateCertificateRequest.certName is required');
        }
        return value;
      })(),
      domainIds: (() {
        final list = _sdkworkAsList(json['domainIds']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      requestedIdentifiers: (() {
        final list = _sdkworkAsList(json['requestedIdentifiers']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      certificateScope: json['certificateScope']?.toString(),
      validationMethod: json['validationMethod']?.toString(),
      challengePresentation: json['challengePresentation']?.toString(),
      caProfile: json['caProfile']?.toString(),
      preferredKeyAlgorithm: json['preferredKeyAlgorithm']?.toString(),
      autoRenew: json['autoRenew'] is bool ? json['autoRenew'] : null,
      renewBeforeDays: json['renewBeforeDays'] is int ? json['renewBeforeDays'] : null,
      providerAccountId: json['providerAccountId']?.toString(),
      acmeAccountId: json['acmeAccountId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'certName': certName,
      'domainIds': domainIds?.map((item) => item).toList(),
      'requestedIdentifiers': requestedIdentifiers?.map((item) => item).toList(),
      'certificateScope': certificateScope,
      'validationMethod': validationMethod,
      'challengePresentation': challengePresentation,
      'caProfile': caProfile,
      'preferredKeyAlgorithm': preferredKeyAlgorithm,
      'autoRenew': autoRenew,
      'renewBeforeDays': renewBeforeDays,
      'providerAccountId': providerAccountId,
      'acmeAccountId': acmeAccountId,
    };
  }
}

class CertificateRenewalResponse {
  final String id;
  final String certificateId;
  final String triggerKind;
  final String status;
  final int attemptNo;
  final String? previousVersionId;
  final String? resultingVersionId;
  final String? previousNotBefore;
  final String? previousNotAfter;
  final String? newNotBefore;
  final String? newNotAfter;
  final String scheduledAt;
  final String? startedAt;
  final String? finishedAt;
  final String? lastErrorCode;
  final String createdAt;

  CertificateRenewalResponse({
    required this.id,
    required this.certificateId,
    required this.triggerKind,
    required this.status,
    required this.attemptNo,
    this.previousVersionId,
    this.resultingVersionId,
    this.previousNotBefore,
    this.previousNotAfter,
    this.newNotBefore,
    this.newNotAfter,
    required this.scheduledAt,
    this.startedAt,
    this.finishedAt,
    this.lastErrorCode,
    required this.createdAt
  });

  factory CertificateRenewalResponse.fromJson(Map<String, dynamic> json) {
    return CertificateRenewalResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('CertificateRenewalResponse.id is required');
        }
        return value;
      })(),
      certificateId: (() {
        final value = json['certificateId']?.toString();
        if (value == null) {
          throw FormatException('CertificateRenewalResponse.certificateId is required');
        }
        return value;
      })(),
      triggerKind: (() {
        final value = json['triggerKind']?.toString();
        if (value == null) {
          throw FormatException('CertificateRenewalResponse.triggerKind is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('CertificateRenewalResponse.status is required');
        }
        return value;
      })(),
      attemptNo: (() {
        final value = json['attemptNo'];
        if (value is! int) {
          throw FormatException('CertificateRenewalResponse.attemptNo is required');
        }
        return value;
      })(),
      previousVersionId: json['previousVersionId']?.toString(),
      resultingVersionId: json['resultingVersionId']?.toString(),
      previousNotBefore: json['previousNotBefore']?.toString(),
      previousNotAfter: json['previousNotAfter']?.toString(),
      newNotBefore: json['newNotBefore']?.toString(),
      newNotAfter: json['newNotAfter']?.toString(),
      scheduledAt: (() {
        final value = json['scheduledAt']?.toString();
        if (value == null) {
          throw FormatException('CertificateRenewalResponse.scheduledAt is required');
        }
        return value;
      })(),
      startedAt: json['startedAt']?.toString(),
      finishedAt: json['finishedAt']?.toString(),
      lastErrorCode: json['lastErrorCode']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('CertificateRenewalResponse.createdAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'certificateId': certificateId,
      'triggerKind': triggerKind,
      'status': status,
      'attemptNo': attemptNo,
      'previousVersionId': previousVersionId,
      'resultingVersionId': resultingVersionId,
      'previousNotBefore': previousNotBefore,
      'previousNotAfter': previousNotAfter,
      'newNotBefore': newNotBefore,
      'newNotAfter': newNotAfter,
      'scheduledAt': scheduledAt,
      'startedAt': startedAt,
      'finishedAt': finishedAt,
      'lastErrorCode': lastErrorCode,
      'createdAt': createdAt,
    };
  }
}

class CertificateChallengePresentationResponse {
  final String identifier;
  final String? recordName;
  final String? recordType;
  final String? recordValue;
  final String? expiresAt;
  final String status;

  CertificateChallengePresentationResponse({
    required this.identifier,
    this.recordName,
    this.recordType,
    this.recordValue,
    this.expiresAt,
    required this.status
  });

  factory CertificateChallengePresentationResponse.fromJson(Map<String, dynamic> json) {
    return CertificateChallengePresentationResponse(
      identifier: (() {
        final value = json['identifier']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengePresentationResponse.identifier is required');
        }
        return value;
      })(),
      recordName: json['recordName']?.toString(),
      recordType: json['recordType']?.toString(),
      recordValue: json['recordValue']?.toString(),
      expiresAt: json['expiresAt']?.toString(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengePresentationResponse.status is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'identifier': identifier,
      'recordName': recordName,
      'recordType': recordType,
      'recordValue': recordValue,
      'expiresAt': expiresAt,
      'status': status,
    };
  }
}

class CertificateChallengePresentationList {
  final String presentationMode;
  final bool presentationReleased;
  final String? pendingReason;
  final String? error;
  final List<CertificateChallengePresentationResponse> items;

  CertificateChallengePresentationList({
    required this.presentationMode,
    required this.presentationReleased,
    this.pendingReason,
    this.error,
    required this.items
  });

  factory CertificateChallengePresentationList.fromJson(Map<String, dynamic> json) {
    return CertificateChallengePresentationList(
      presentationMode: (() {
        final value = json['presentationMode']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengePresentationList.presentationMode is required');
        }
        return value;
      })(),
      presentationReleased: (() {
        final value = json['presentationReleased'];
        if (value is! bool) {
          throw FormatException('CertificateChallengePresentationList.presentationReleased is required');
        }
        return value;
      })(),
      pendingReason: json['pendingReason']?.toString(),
      error: json['error']?.toString(),
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          throw FormatException('CertificateChallengePresentationList.items is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : CertificateChallengePresentationResponse.fromJson(map);
      })())
            .whereType<CertificateChallengePresentationResponse>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'presentationMode': presentationMode,
      'presentationReleased': presentationReleased,
      'pendingReason': pendingReason,
      'error': error,
      'items': items.map((item) => item.toJson()).toList(),
    };
  }
}

class CertificateChallengeReleaseResult {
  final bool accepted;

  CertificateChallengeReleaseResult({
    required this.accepted
  });

  factory CertificateChallengeReleaseResult.fromJson(Map<String, dynamic> json) {
    return CertificateChallengeReleaseResult(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('CertificateChallengeReleaseResult.accepted is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
    };
  }
}

class CertificateChallengeCheckResolver {
  final String resolver;
  final List<String> observed;
  final String? error;

  CertificateChallengeCheckResolver({
    required this.resolver,
    required this.observed,
    this.error
  });

  factory CertificateChallengeCheckResolver.fromJson(Map<String, dynamic> json) {
    return CertificateChallengeCheckResolver(
      resolver: (() {
        final value = json['resolver']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengeCheckResolver.resolver is required');
        }
        return value;
      })(),
      observed: (() {
        final list = _sdkworkAsList(json['observed']);
        if (list == null) {
          throw FormatException('CertificateChallengeCheckResolver.observed is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      error: json['error']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'resolver': resolver,
      'observed': observed.map((item) => item).toList(),
      'error': error,
    };
  }
}

class CertificateChallengeCheckItem {
  final String identifier;
  final String recordName;
  final String recordType;
  final String recordValue;
  final bool visible;
  final List<CertificateChallengeCheckResolver> resolvers;

  CertificateChallengeCheckItem({
    required this.identifier,
    required this.recordName,
    required this.recordType,
    required this.recordValue,
    required this.visible,
    required this.resolvers
  });

  factory CertificateChallengeCheckItem.fromJson(Map<String, dynamic> json) {
    return CertificateChallengeCheckItem(
      identifier: (() {
        final value = json['identifier']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengeCheckItem.identifier is required');
        }
        return value;
      })(),
      recordName: (() {
        final value = json['recordName']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengeCheckItem.recordName is required');
        }
        return value;
      })(),
      recordType: (() {
        final value = json['recordType']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengeCheckItem.recordType is required');
        }
        return value;
      })(),
      recordValue: (() {
        final value = json['recordValue']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengeCheckItem.recordValue is required');
        }
        return value;
      })(),
      visible: (() {
        final value = json['visible'];
        if (value is! bool) {
          throw FormatException('CertificateChallengeCheckItem.visible is required');
        }
        return value;
      })(),
      resolvers: (() {
        final list = _sdkworkAsList(json['resolvers']);
        if (list == null) {
          throw FormatException('CertificateChallengeCheckItem.resolvers is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : CertificateChallengeCheckResolver.fromJson(map);
      })())
            .whereType<CertificateChallengeCheckResolver>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'identifier': identifier,
      'recordName': recordName,
      'recordType': recordType,
      'recordValue': recordValue,
      'visible': visible,
      'resolvers': resolvers.map((item) => item.toJson()).toList(),
    };
  }
}

class CertificateChallengeCheckResponse {
  final String checkedAt;
  final bool allVisible;
  final List<CertificateChallengeCheckItem> items;

  CertificateChallengeCheckResponse({
    required this.checkedAt,
    required this.allVisible,
    required this.items
  });

  factory CertificateChallengeCheckResponse.fromJson(Map<String, dynamic> json) {
    return CertificateChallengeCheckResponse(
      checkedAt: (() {
        final value = json['checkedAt']?.toString();
        if (value == null) {
          throw FormatException('CertificateChallengeCheckResponse.checkedAt is required');
        }
        return value;
      })(),
      allVisible: (() {
        final value = json['allVisible'];
        if (value is! bool) {
          throw FormatException('CertificateChallengeCheckResponse.allVisible is required');
        }
        return value;
      })(),
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          throw FormatException('CertificateChallengeCheckResponse.items is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : CertificateChallengeCheckItem.fromJson(map);
      })())
            .whereType<CertificateChallengeCheckItem>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'checkedAt': checkedAt,
      'allVisible': allVisible,
      'items': items.map((item) => item.toJson()).toList(),
    };
  }
}

class CertificateArchiveRetryResult {
  final bool accepted;
  final String archiveStatus;

  CertificateArchiveRetryResult({
    required this.accepted,
    required this.archiveStatus
  });

  factory CertificateArchiveRetryResult.fromJson(Map<String, dynamic> json) {
    return CertificateArchiveRetryResult(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('CertificateArchiveRetryResult.accepted is required');
        }
        return value;
      })(),
      archiveStatus: (() {
        final value = json['archiveStatus']?.toString();
        if (value == null) {
          throw FormatException('CertificateArchiveRetryResult.archiveStatus is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'archiveStatus': archiveStatus,
    };
  }
}

class CertificateArtifactResponse {
  final String fileName;
  final String mediaType;
  final String sizeBytes;
  final String sha256;
  final String contentBase64;

  CertificateArtifactResponse({
    required this.fileName,
    required this.mediaType,
    required this.sizeBytes,
    required this.sha256,
    required this.contentBase64
  });

  factory CertificateArtifactResponse.fromJson(Map<String, dynamic> json) {
    return CertificateArtifactResponse(
      fileName: (() {
        final value = json['fileName']?.toString();
        if (value == null) {
          throw FormatException('CertificateArtifactResponse.fileName is required');
        }
        return value;
      })(),
      mediaType: (() {
        final value = json['mediaType']?.toString();
        if (value == null) {
          throw FormatException('CertificateArtifactResponse.mediaType is required');
        }
        return value;
      })(),
      sizeBytes: (() {
        final value = json['sizeBytes']?.toString();
        if (value == null) {
          throw FormatException('CertificateArtifactResponse.sizeBytes is required');
        }
        return value;
      })(),
      sha256: (() {
        final value = json['sha256']?.toString();
        if (value == null) {
          throw FormatException('CertificateArtifactResponse.sha256 is required');
        }
        return value;
      })(),
      contentBase64: (() {
        final value = json['contentBase64']?.toString();
        if (value == null) {
          throw FormatException('CertificateArtifactResponse.contentBase64 is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'fileName': fileName,
      'mediaType': mediaType,
      'sizeBytes': sizeBytes,
      'sha256': sha256,
      'contentBase64': contentBase64,
    };
  }
}

class CertificateResponse {
  final String id;
  final String certName;
  final String certificateSource;
  final String caProfile;
  final String certificateScope;
  final String validationMethod;
  final String presentationMode;
  final String? providerAccountId;
  final String preferredKeyAlgorithm;
  final List<String> identifiers;
  final String? currentVersionId;
  final String? issuer;
  final String? notBefore;
  final String? notAfter;
  final bool autoRenew;
  final String renewalStatus;
  final String status;
  final int renewBeforeDays;
  final String? renewalDueAt;
  final int? daysUntilExpiry;
  final String? validityPhase;
  final String? lastRenewalAt;
  final int renewalFailureCount;
  final bool? enabled;
  final String archiveStatus;
  final String? archiveSpaceId;
  final String? archiveFolderNodeId;
  final String? revokedAt;
  final String? revocationReason;
  final String createdAt;
  final String updatedAt;
  final String version;

  CertificateResponse({
    required this.id,
    required this.certName,
    required this.certificateSource,
    required this.caProfile,
    required this.certificateScope,
    required this.validationMethod,
    required this.presentationMode,
    this.providerAccountId,
    required this.preferredKeyAlgorithm,
    required this.identifiers,
    this.currentVersionId,
    this.issuer,
    this.notBefore,
    this.notAfter,
    required this.autoRenew,
    required this.renewalStatus,
    required this.status,
    required this.renewBeforeDays,
    this.renewalDueAt,
    this.daysUntilExpiry,
    this.validityPhase,
    this.lastRenewalAt,
    required this.renewalFailureCount,
    this.enabled,
    required this.archiveStatus,
    this.archiveSpaceId,
    this.archiveFolderNodeId,
    this.revokedAt,
    this.revocationReason,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory CertificateResponse.fromJson(Map<String, dynamic> json) {
    return CertificateResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.id is required');
        }
        return value;
      })(),
      certName: (() {
        final value = json['certName']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.certName is required');
        }
        return value;
      })(),
      certificateSource: (() {
        final value = json['certificateSource']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.certificateSource is required');
        }
        return value;
      })(),
      caProfile: (() {
        final value = json['caProfile']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.caProfile is required');
        }
        return value;
      })(),
      certificateScope: (() {
        final value = json['certificateScope']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.certificateScope is required');
        }
        return value;
      })(),
      validationMethod: (() {
        final value = json['validationMethod']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.validationMethod is required');
        }
        return value;
      })(),
      presentationMode: (() {
        final value = json['presentationMode']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.presentationMode is required');
        }
        return value;
      })(),
      providerAccountId: json['providerAccountId']?.toString(),
      preferredKeyAlgorithm: (() {
        final value = json['preferredKeyAlgorithm']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.preferredKeyAlgorithm is required');
        }
        return value;
      })(),
      identifiers: (() {
        final list = _sdkworkAsList(json['identifiers']);
        if (list == null) {
          throw FormatException('CertificateResponse.identifiers is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      currentVersionId: json['currentVersionId']?.toString(),
      issuer: json['issuer']?.toString(),
      notBefore: json['notBefore']?.toString(),
      notAfter: json['notAfter']?.toString(),
      autoRenew: (() {
        final value = json['autoRenew'];
        if (value is! bool) {
          throw FormatException('CertificateResponse.autoRenew is required');
        }
        return value;
      })(),
      renewalStatus: (() {
        final value = json['renewalStatus']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.renewalStatus is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.status is required');
        }
        return value;
      })(),
      renewBeforeDays: (() {
        final value = json['renewBeforeDays'];
        if (value is! int) {
          throw FormatException('CertificateResponse.renewBeforeDays is required');
        }
        return value;
      })(),
      renewalDueAt: json['renewalDueAt']?.toString(),
      daysUntilExpiry: json['daysUntilExpiry'] is int ? json['daysUntilExpiry'] : null,
      validityPhase: json['validityPhase']?.toString(),
      lastRenewalAt: json['lastRenewalAt']?.toString(),
      renewalFailureCount: (() {
        final value = json['renewalFailureCount'];
        if (value is! int) {
          throw FormatException('CertificateResponse.renewalFailureCount is required');
        }
        return value;
      })(),
      enabled: json['enabled'] is bool ? json['enabled'] : null,
      archiveStatus: (() {
        final value = json['archiveStatus']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.archiveStatus is required');
        }
        return value;
      })(),
      archiveSpaceId: json['archiveSpaceId']?.toString(),
      archiveFolderNodeId: json['archiveFolderNodeId']?.toString(),
      revokedAt: json['revokedAt']?.toString(),
      revocationReason: json['revocationReason']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('CertificateResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'certName': certName,
      'certificateSource': certificateSource,
      'caProfile': caProfile,
      'certificateScope': certificateScope,
      'validationMethod': validationMethod,
      'presentationMode': presentationMode,
      'providerAccountId': providerAccountId,
      'preferredKeyAlgorithm': preferredKeyAlgorithm,
      'identifiers': identifiers.map((item) => item).toList(),
      'currentVersionId': currentVersionId,
      'issuer': issuer,
      'notBefore': notBefore,
      'notAfter': notAfter,
      'autoRenew': autoRenew,
      'renewalStatus': renewalStatus,
      'status': status,
      'renewBeforeDays': renewBeforeDays,
      'renewalDueAt': renewalDueAt,
      'daysUntilExpiry': daysUntilExpiry,
      'validityPhase': validityPhase,
      'lastRenewalAt': lastRenewalAt,
      'renewalFailureCount': renewalFailureCount,
      'enabled': enabled,
      'archiveStatus': archiveStatus,
      'archiveSpaceId': archiveSpaceId,
      'archiveFolderNodeId': archiveFolderNodeId,
      'revokedAt': revokedAt,
      'revocationReason': revocationReason,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateHealthCheckRequest {
  final int checkType;
  final String? checkUrl;
  final int? checkInterval;
  final int? timeoutMs;
  final int? retryCount;

  CreateHealthCheckRequest({
    required this.checkType,
    this.checkUrl,
    this.checkInterval,
    this.timeoutMs,
    this.retryCount
  });

  factory CreateHealthCheckRequest.fromJson(Map<String, dynamic> json) {
    return CreateHealthCheckRequest(
      checkType: (() {
        final value = json['checkType'];
        if (value is! int) {
          throw FormatException('CreateHealthCheckRequest.checkType is required');
        }
        return value;
      })(),
      checkUrl: json['checkUrl']?.toString(),
      checkInterval: json['checkInterval'] is int ? json['checkInterval'] : null,
      timeoutMs: json['timeoutMs'] is int ? json['timeoutMs'] : null,
      retryCount: json['retryCount'] is int ? json['retryCount'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'checkType': checkType,
      'checkUrl': checkUrl,
      'checkInterval': checkInterval,
      'timeoutMs': timeoutMs,
      'retryCount': retryCount,
    };
  }
}

class HealthCheckResponse {
  final String? id;
  final int? checkType;
  final String? checkUrl;
  final int? checkInterval;
  final int? status;
  final String? createdAt;

  HealthCheckResponse({
    this.id,
    this.checkType,
    this.checkUrl,
    this.checkInterval,
    this.status,
    this.createdAt
  });

  factory HealthCheckResponse.fromJson(Map<String, dynamic> json) {
    return HealthCheckResponse(
      id: json['id']?.toString(),
      checkType: json['checkType'] is int ? json['checkType'] : null,
      checkUrl: json['checkUrl']?.toString(),
      checkInterval: json['checkInterval'] is int ? json['checkInterval'] : null,
      status: json['status'] is int ? json['status'] : null,
      createdAt: json['createdAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'checkType': checkType,
      'checkUrl': checkUrl,
      'checkInterval': checkInterval,
      'status': status,
      'createdAt': createdAt,
    };
  }
}

class ArtifactResponse {
  final String? id;
  final String? siteId;
  final int? packageType;
  final String? fileName;
  final String? contentType;
  final String? contentLength;
  final String? checksumSha256;
  final String? driveNodeId;
  final String? uploadSessionId;
  final int? status;
  final String? createdAt;

  ArtifactResponse({
    this.id,
    this.siteId,
    this.packageType,
    this.fileName,
    this.contentType,
    this.contentLength,
    this.checksumSha256,
    this.driveNodeId,
    this.uploadSessionId,
    this.status,
    this.createdAt
  });

  factory ArtifactResponse.fromJson(Map<String, dynamic> json) {
    return ArtifactResponse(
      id: json['id']?.toString(),
      siteId: json['siteId']?.toString(),
      packageType: json['packageType'] is int ? json['packageType'] : null,
      fileName: json['fileName']?.toString(),
      contentType: json['contentType']?.toString(),
      contentLength: json['contentLength']?.toString(),
      checksumSha256: json['checksumSha256']?.toString(),
      driveNodeId: json['driveNodeId']?.toString(),
      uploadSessionId: json['uploadSessionId']?.toString(),
      status: json['status'] is int ? json['status'] : null,
      createdAt: json['createdAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'siteId': siteId,
      'packageType': packageType,
      'fileName': fileName,
      'contentType': contentType,
      'contentLength': contentLength,
      'checksumSha256': checksumSha256,
      'driveNodeId': driveNodeId,
      'uploadSessionId': uploadSessionId,
      'status': status,
      'createdAt': createdAt,
    };
  }
}

class CreateArtifactRequest {
  final String? siteId;
  final int packageType;
  final String fileName;
  final String contentType;
  final String contentLength;
  final String? checksumSha256;
  final String driveUploadSessionId;
  final String? driveUploadItemId;
  final String driveSpaceId;
  final String driveNodeId;
  final String idempotencyKey;

  CreateArtifactRequest({
    this.siteId,
    required this.packageType,
    required this.fileName,
    required this.contentType,
    required this.contentLength,
    this.checksumSha256,
    required this.driveUploadSessionId,
    this.driveUploadItemId,
    required this.driveSpaceId,
    required this.driveNodeId,
    required this.idempotencyKey
  });

  factory CreateArtifactRequest.fromJson(Map<String, dynamic> json) {
    return CreateArtifactRequest(
      siteId: json['siteId']?.toString(),
      packageType: (() {
        final value = json['packageType'];
        if (value is! int) {
          throw FormatException('CreateArtifactRequest.packageType is required');
        }
        return value;
      })(),
      fileName: (() {
        final value = json['fileName']?.toString();
        if (value == null) {
          throw FormatException('CreateArtifactRequest.fileName is required');
        }
        return value;
      })(),
      contentType: (() {
        final value = json['contentType']?.toString();
        if (value == null) {
          throw FormatException('CreateArtifactRequest.contentType is required');
        }
        return value;
      })(),
      contentLength: (() {
        final value = json['contentLength']?.toString();
        if (value == null) {
          throw FormatException('CreateArtifactRequest.contentLength is required');
        }
        return value;
      })(),
      checksumSha256: json['checksumSha256']?.toString(),
      driveUploadSessionId: (() {
        final value = json['driveUploadSessionId']?.toString();
        if (value == null) {
          throw FormatException('CreateArtifactRequest.driveUploadSessionId is required');
        }
        return value;
      })(),
      driveUploadItemId: json['driveUploadItemId']?.toString(),
      driveSpaceId: (() {
        final value = json['driveSpaceId']?.toString();
        if (value == null) {
          throw FormatException('CreateArtifactRequest.driveSpaceId is required');
        }
        return value;
      })(),
      driveNodeId: (() {
        final value = json['driveNodeId']?.toString();
        if (value == null) {
          throw FormatException('CreateArtifactRequest.driveNodeId is required');
        }
        return value;
      })(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('CreateArtifactRequest.idempotencyKey is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'siteId': siteId,
      'packageType': packageType,
      'fileName': fileName,
      'contentType': contentType,
      'contentLength': contentLength,
      'checksumSha256': checksumSha256,
      'driveUploadSessionId': driveUploadSessionId,
      'driveUploadItemId': driveUploadItemId,
      'driveSpaceId': driveSpaceId,
      'driveNodeId': driveNodeId,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class CreateDeployUploadSessionRequest {
  final String? siteId;
  final int packageType;
  final String fileName;
  final String contentType;
  final String contentLength;
  final String? checksum;
  final String idempotencyKey;

  CreateDeployUploadSessionRequest({
    this.siteId,
    required this.packageType,
    required this.fileName,
    required this.contentType,
    required this.contentLength,
    this.checksum,
    required this.idempotencyKey
  });

  factory CreateDeployUploadSessionRequest.fromJson(Map<String, dynamic> json) {
    return CreateDeployUploadSessionRequest(
      siteId: json['siteId']?.toString(),
      packageType: (() {
        final value = json['packageType'];
        if (value is! int) {
          throw FormatException('CreateDeployUploadSessionRequest.packageType is required');
        }
        return value;
      })(),
      fileName: (() {
        final value = json['fileName']?.toString();
        if (value == null) {
          throw FormatException('CreateDeployUploadSessionRequest.fileName is required');
        }
        return value;
      })(),
      contentType: (() {
        final value = json['contentType']?.toString();
        if (value == null) {
          throw FormatException('CreateDeployUploadSessionRequest.contentType is required');
        }
        return value;
      })(),
      contentLength: (() {
        final value = json['contentLength']?.toString();
        if (value == null) {
          throw FormatException('CreateDeployUploadSessionRequest.contentLength is required');
        }
        return value;
      })(),
      checksum: json['checksum']?.toString(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('CreateDeployUploadSessionRequest.idempotencyKey is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'siteId': siteId,
      'packageType': packageType,
      'fileName': fileName,
      'contentType': contentType,
      'contentLength': contentLength,
      'checksum': checksum,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class DeployUploadSessionResponse {
  final String? id;
  final String? siteId;
  final int? packageType;
  final String? fileName;
  final String? contentType;
  final String? contentLength;
  final String? checksum;
  final int? status;
  final String? driveUploadSessionId;
  final String? driveUploadItemId;
  final String? driveSpaceId;
  final String? driveNodeId;
  final String? createdAt;
  final String? updatedAt;

  DeployUploadSessionResponse({
    this.id,
    this.siteId,
    this.packageType,
    this.fileName,
    this.contentType,
    this.contentLength,
    this.checksum,
    this.status,
    this.driveUploadSessionId,
    this.driveUploadItemId,
    this.driveSpaceId,
    this.driveNodeId,
    this.createdAt,
    this.updatedAt
  });

  factory DeployUploadSessionResponse.fromJson(Map<String, dynamic> json) {
    return DeployUploadSessionResponse(
      id: json['id']?.toString(),
      siteId: json['siteId']?.toString(),
      packageType: json['packageType'] is int ? json['packageType'] : null,
      fileName: json['fileName']?.toString(),
      contentType: json['contentType']?.toString(),
      contentLength: json['contentLength']?.toString(),
      checksum: json['checksum']?.toString(),
      status: json['status'] is int ? json['status'] : null,
      driveUploadSessionId: json['driveUploadSessionId']?.toString(),
      driveUploadItemId: json['driveUploadItemId']?.toString(),
      driveSpaceId: json['driveSpaceId']?.toString(),
      driveNodeId: json['driveNodeId']?.toString(),
      createdAt: json['createdAt']?.toString(),
      updatedAt: json['updatedAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'siteId': siteId,
      'packageType': packageType,
      'fileName': fileName,
      'contentType': contentType,
      'contentLength': contentLength,
      'checksum': checksum,
      'status': status,
      'driveUploadSessionId': driveUploadSessionId,
      'driveUploadItemId': driveUploadItemId,
      'driveSpaceId': driveSpaceId,
      'driveNodeId': driveNodeId,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
    };
  }
}

class CompletedUploadPartInput {
  final String partNo;
  final String etag;

  CompletedUploadPartInput({
    required this.partNo,
    required this.etag
  });

  factory CompletedUploadPartInput.fromJson(Map<String, dynamic> json) {
    return CompletedUploadPartInput(
      partNo: (() {
        final value = json['partNo']?.toString();
        if (value == null) {
          throw FormatException('CompletedUploadPartInput.partNo is required');
        }
        return value;
      })(),
      etag: (() {
        final value = json['etag']?.toString();
        if (value == null) {
          throw FormatException('CompletedUploadPartInput.etag is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'partNo': partNo,
      'etag': etag,
    };
  }
}

class CompleteDeployUploadSessionRequest {
  final String checksumSha256Hex;
  final String? contentLength;
  final String? contentType;
  final List<CompletedUploadPartInput>? parts;

  CompleteDeployUploadSessionRequest({
    required this.checksumSha256Hex,
    this.contentLength,
    this.contentType,
    this.parts
  });

  factory CompleteDeployUploadSessionRequest.fromJson(Map<String, dynamic> json) {
    return CompleteDeployUploadSessionRequest(
      checksumSha256Hex: (() {
        final value = json['checksumSha256Hex']?.toString();
        if (value == null) {
          throw FormatException('CompleteDeployUploadSessionRequest.checksumSha256Hex is required');
        }
        return value;
      })(),
      contentLength: json['contentLength']?.toString(),
      contentType: json['contentType']?.toString(),
      parts: (() {
        final list = _sdkworkAsList(json['parts']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : CompletedUploadPartInput.fromJson(map);
      })())
            .whereType<CompletedUploadPartInput>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'checksumSha256Hex': checksumSha256Hex,
      'contentLength': contentLength,
      'contentType': contentType,
      'parts': parts?.map((item) => item.toJson()).toList(),
    };
  }
}

class SdkWorkApiResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SdkWorkApiResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SdkWorkApiResponse.fromJson(Map<String, dynamic> json) {
    return SdkWorkApiResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SdkWorkApiResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SdkWorkApiResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SdkWorkResourceData {
  final Map<String, dynamic> item;

  SdkWorkResourceData({
    required this.item
  });

  factory SdkWorkResourceData.fromJson(Map<String, dynamic> json) {
    return SdkWorkResourceData(
      item: (() {
        final map = _sdkworkAsMap(json['item']);
        if (map == null) {
          throw FormatException('SdkWorkResourceData.item is required');
        }
        return map;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'item': item,
    };
  }
}

class SdkWorkPageData {
  final List<Map<String, dynamic>> items;
  final PageInfo pageInfo;

  SdkWorkPageData({
    required this.items,
    required this.pageInfo
  });

  factory SdkWorkPageData.fromJson(Map<String, dynamic> json) {
    return SdkWorkPageData(
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          throw FormatException('SdkWorkPageData.items is required');
        }
        return list
            .map((item) => _sdkworkAsMap(item))
            .whereType<Map<String, dynamic>>()
            .toList();
      })(),
      pageInfo: (() {
        final map = _sdkworkAsMap(json['pageInfo']);
        if (map == null) {
          throw FormatException('SdkWorkPageData.pageInfo is required');
        }
        return PageInfo.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'items': items.map((item) => item).toList(),
      'pageInfo': pageInfo.toJson(),
    };
  }
}

class PageInfo {
  final String mode;
  final int? page;
  final int? pageSize;
  final String? totalItems;
  final int? totalPages;
  final String? nextCursor;
  final bool? hasMore;

  PageInfo({
    required this.mode,
    this.page,
    this.pageSize,
    this.totalItems,
    this.totalPages,
    this.nextCursor,
    this.hasMore
  });

  factory PageInfo.fromJson(Map<String, dynamic> json) {
    return PageInfo(
      mode: (() {
        final value = json['mode']?.toString();
        if (value == null) {
          throw FormatException('PageInfo.mode is required');
        }
        return value;
      })(),
      page: json['page'] is int ? json['page'] : null,
      pageSize: json['pageSize'] is int ? json['pageSize'] : null,
      totalItems: json['totalItems']?.toString(),
      totalPages: json['totalPages'] is int ? json['totalPages'] : null,
      nextCursor: json['nextCursor']?.toString(),
      hasMore: json['hasMore'] is bool ? json['hasMore'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'mode': mode,
      'page': page,
      'pageSize': pageSize,
      'totalItems': totalItems,
      'totalPages': totalPages,
      'nextCursor': nextCursor,
      'hasMore': hasMore,
    };
  }
}

class FieldError {
  final String field;
  final String message;
  final int? code;
  final String? i18nKey;
  final Map<String, dynamic>? params;

  FieldError({
    required this.field,
    required this.message,
    this.code,
    this.i18nKey,
    this.params
  });

  factory FieldError.fromJson(Map<String, dynamic> json) {
    return FieldError(
      field: (() {
        final value = json['field']?.toString();
        if (value == null) {
          throw FormatException('FieldError.field is required');
        }
        return value;
      })(),
      message: (() {
        final value = json['message']?.toString();
        if (value == null) {
          throw FormatException('FieldError.message is required');
        }
        return value;
      })(),
      code: json['code'] is int ? json['code'] : null,
      i18nKey: json['i18nKey']?.toString(),
      params: (() {
        final map = _sdkworkAsMap(json['params']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'field': field,
      'message': message,
      'code': code,
      'i18nKey': i18nKey,
      'params': params?.map((key, item) => MapEntry(key, item)),
    };
  }
}

class CreateAppRequest {
  final String name;
  final String? slug;
  final String appKind;
  final String? ownerType;
  final String? description;
  final String? defaultEnvironment;
  final Map<String, dynamic>? metadata;
  final String? appDomainLabel;
  final List<String>? appDomainSuffixes;
  final List<AppSourceSpecDefinition>? sourceSpecs;
  final String? idempotencyKey;

  CreateAppRequest({
    required this.name,
    this.slug,
    required this.appKind,
    this.ownerType,
    this.description,
    this.defaultEnvironment,
    this.metadata,
    this.appDomainLabel,
    this.appDomainSuffixes,
    this.sourceSpecs,
    this.idempotencyKey
  });

  factory CreateAppRequest.fromJson(Map<String, dynamic> json) {
    return CreateAppRequest(
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('CreateAppRequest.name is required');
        }
        return value;
      })(),
      slug: json['slug']?.toString(),
      appKind: (() {
        final value = json['appKind']?.toString();
        if (value == null) {
          throw FormatException('CreateAppRequest.appKind is required');
        }
        return value;
      })(),
      ownerType: json['ownerType']?.toString(),
      description: json['description']?.toString(),
      defaultEnvironment: json['defaultEnvironment']?.toString(),
      metadata: _sdkworkAsMap(json['metadata']),
      appDomainLabel: json['appDomainLabel']?.toString(),
      appDomainSuffixes: (() {
        final list = _sdkworkAsList(json['appDomainSuffixes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      sourceSpecs: (() {
        final list = _sdkworkAsList(json['sourceSpecs']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : AppSourceSpecDefinition.fromJson(map);
      })())
            .whereType<AppSourceSpecDefinition>()
            .toList();
      })(),
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'name': name,
      'slug': slug,
      'appKind': appKind,
      'ownerType': ownerType,
      'description': description,
      'defaultEnvironment': defaultEnvironment,
      'metadata': metadata,
      'appDomainLabel': appDomainLabel,
      'appDomainSuffixes': appDomainSuffixes?.map((item) => item).toList(),
      'sourceSpecs': sourceSpecs?.map((item) => item.toJson()).toList(),
      'idempotencyKey': idempotencyKey,
    };
  }
}

class AppResponse {
  final String id;
  final String deployApplicationId;
  final String name;
  final String slug;
  final String appKind;
  final String appStatus;
  final String? description;
  final int? type;
  final Map<String, dynamic>? runtimeConfig;
  final String? currentRevisionId;
  final String? desiredRevisionId;
  final String defaultEnvironment;
  final Map<String, dynamic>? metadata;
  final String? platformTargetCount;
  final String? appDomainLabel;
  final List<String>? appDomainSuffixes;
  final String? latestReleaseTag;
  final String ownerType;
  final String ownershipScope;
  final String? ownerUserId;
  final String? ownerId;
  final String tenantId;
  final String organizationId;
  final String? createdBy;
  final String? updatedBy;
  final String? activatedAt;
  final String? pausedAt;
  final String? archivedAt;
  final bool nginxConfigOverridden;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppResponse({
    required this.id,
    required this.deployApplicationId,
    required this.name,
    required this.slug,
    required this.appKind,
    required this.appStatus,
    this.description,
    this.type,
    this.runtimeConfig,
    this.currentRevisionId,
    this.desiredRevisionId,
    required this.defaultEnvironment,
    this.metadata,
    this.platformTargetCount,
    this.appDomainLabel,
    this.appDomainSuffixes,
    this.latestReleaseTag,
    required this.ownerType,
    required this.ownershipScope,
    this.ownerUserId,
    this.ownerId,
    required this.tenantId,
    required this.organizationId,
    this.createdBy,
    this.updatedBy,
    this.activatedAt,
    this.pausedAt,
    this.archivedAt,
    required this.nginxConfigOverridden,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppResponse.fromJson(Map<String, dynamic> json) {
    return AppResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.id is required');
        }
        return value;
      })(),
      deployApplicationId: (() {
        final value = json['deployApplicationId']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.deployApplicationId is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.name is required');
        }
        return value;
      })(),
      slug: (() {
        final value = json['slug']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.slug is required');
        }
        return value;
      })(),
      appKind: (() {
        final value = json['appKind']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.appKind is required');
        }
        return value;
      })(),
      appStatus: (() {
        final value = json['appStatus']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.appStatus is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      type: json['type'] is int ? json['type'] : null,
      runtimeConfig: _sdkworkAsMap(json['runtimeConfig']),
      currentRevisionId: json['currentRevisionId']?.toString(),
      desiredRevisionId: json['desiredRevisionId']?.toString(),
      defaultEnvironment: (() {
        final value = json['defaultEnvironment']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.defaultEnvironment is required');
        }
        return value;
      })(),
      metadata: _sdkworkAsMap(json['metadata']),
      platformTargetCount: json['platformTargetCount']?.toString(),
      appDomainLabel: json['appDomainLabel']?.toString(),
      appDomainSuffixes: (() {
        final list = _sdkworkAsList(json['appDomainSuffixes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      latestReleaseTag: json['latestReleaseTag']?.toString(),
      ownerType: (() {
        final value = json['ownerType']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.ownerType is required');
        }
        return value;
      })(),
      ownershipScope: (() {
        final value = json['ownershipScope']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.ownershipScope is required');
        }
        return value;
      })(),
      ownerUserId: json['ownerUserId']?.toString(),
      ownerId: json['ownerId']?.toString(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.tenantId is required');
        }
        return value;
      })(),
      organizationId: (() {
        final value = json['organizationId']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.organizationId is required');
        }
        return value;
      })(),
      createdBy: json['createdBy']?.toString(),
      updatedBy: json['updatedBy']?.toString(),
      activatedAt: json['activatedAt']?.toString(),
      pausedAt: json['pausedAt']?.toString(),
      archivedAt: json['archivedAt']?.toString(),
      nginxConfigOverridden: (() {
        final value = json['nginxConfigOverridden'];
        if (value is! bool) {
          throw FormatException('AppResponse.nginxConfigOverridden is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'deployApplicationId': deployApplicationId,
      'name': name,
      'slug': slug,
      'appKind': appKind,
      'appStatus': appStatus,
      'description': description,
      'type': type,
      'runtimeConfig': runtimeConfig,
      'currentRevisionId': currentRevisionId,
      'desiredRevisionId': desiredRevisionId,
      'defaultEnvironment': defaultEnvironment,
      'metadata': metadata,
      'platformTargetCount': platformTargetCount,
      'appDomainLabel': appDomainLabel,
      'appDomainSuffixes': appDomainSuffixes?.map((item) => item).toList(),
      'latestReleaseTag': latestReleaseTag,
      'ownerType': ownerType,
      'ownershipScope': ownershipScope,
      'ownerUserId': ownerUserId,
      'ownerId': ownerId,
      'tenantId': tenantId,
      'organizationId': organizationId,
      'createdBy': createdBy,
      'updatedBy': updatedBy,
      'activatedAt': activatedAt,
      'pausedAt': pausedAt,
      'archivedAt': archivedAt,
      'nginxConfigOverridden': nginxConfigOverridden,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class AppDomainResponse {
  final String hostname;
  final String kind;
  final String environment;
  final String bindingStatus;
  final String verificationStatus;
  final bool? isCanonical;
  final String? pathPrefix;
  final String? domainId;
  final String? dnsRecordName;
  final String? dnsRecordValue;
  final String? cnameTarget;

  AppDomainResponse({
    required this.hostname,
    required this.kind,
    required this.environment,
    required this.bindingStatus,
    required this.verificationStatus,
    this.isCanonical,
    this.pathPrefix,
    this.domainId,
    this.dnsRecordName,
    this.dnsRecordValue,
    this.cnameTarget
  });

  factory AppDomainResponse.fromJson(Map<String, dynamic> json) {
    return AppDomainResponse(
      hostname: (() {
        final value = json['hostname']?.toString();
        if (value == null) {
          throw FormatException('AppDomainResponse.hostname is required');
        }
        return value;
      })(),
      kind: (() {
        final value = json['kind']?.toString();
        if (value == null) {
          throw FormatException('AppDomainResponse.kind is required');
        }
        return value;
      })(),
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('AppDomainResponse.environment is required');
        }
        return value;
      })(),
      bindingStatus: (() {
        final value = json['bindingStatus']?.toString();
        if (value == null) {
          throw FormatException('AppDomainResponse.bindingStatus is required');
        }
        return value;
      })(),
      verificationStatus: (() {
        final value = json['verificationStatus']?.toString();
        if (value == null) {
          throw FormatException('AppDomainResponse.verificationStatus is required');
        }
        return value;
      })(),
      isCanonical: json['isCanonical'] is bool ? json['isCanonical'] : null,
      pathPrefix: json['pathPrefix']?.toString(),
      domainId: json['domainId']?.toString(),
      dnsRecordName: json['dnsRecordName']?.toString(),
      dnsRecordValue: json['dnsRecordValue']?.toString(),
      cnameTarget: json['cnameTarget']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'hostname': hostname,
      'kind': kind,
      'environment': environment,
      'bindingStatus': bindingStatus,
      'verificationStatus': verificationStatus,
      'isCanonical': isCanonical,
      'pathPrefix': pathPrefix,
      'domainId': domainId,
      'dnsRecordName': dnsRecordName,
      'dnsRecordValue': dnsRecordValue,
      'cnameTarget': cnameTarget,
    };
  }
}

class UpdateAppRequest {
  final String? name;
  final String? description;
  final String? ownerType;
  final String? ownerUserId;
  final String? appStatus;
  final String? defaultEnvironment;
  final Map<String, dynamic>? metadata;
  final String? appKind;
  final String? appDomainLabel;
  final List<String>? appDomainSuffixes;

  UpdateAppRequest({
    this.name,
    this.description,
    this.ownerType,
    this.ownerUserId,
    this.appStatus,
    this.defaultEnvironment,
    this.metadata,
    this.appKind,
    this.appDomainLabel,
    this.appDomainSuffixes
  });

  factory UpdateAppRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAppRequest(
      name: json['name']?.toString(),
      description: json['description']?.toString(),
      ownerType: json['ownerType']?.toString(),
      ownerUserId: json['ownerUserId']?.toString(),
      appStatus: json['appStatus']?.toString(),
      defaultEnvironment: json['defaultEnvironment']?.toString(),
      metadata: _sdkworkAsMap(json['metadata']),
      appKind: json['appKind']?.toString(),
      appDomainLabel: json['appDomainLabel']?.toString(),
      appDomainSuffixes: (() {
        final list = _sdkworkAsList(json['appDomainSuffixes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'name': name,
      'description': description,
      'ownerType': ownerType,
      'ownerUserId': ownerUserId,
      'appStatus': appStatus,
      'defaultEnvironment': defaultEnvironment,
      'metadata': metadata,
      'appKind': appKind,
      'appDomainLabel': appDomainLabel,
      'appDomainSuffixes': appDomainSuffixes?.map((item) => item).toList(),
    };
  }
}

class CreatePlatformTargetRequest {
  final String targetKey;
  final String platform;
  final String? techStack;
  final String? bundleId;
  final String? packageName;
  final String? appId;
  final String? bundleName;
  final String? buildTemplateId;
  final List<String>? allowedChannels;
  final String? idempotencyKey;

  CreatePlatformTargetRequest({
    required this.targetKey,
    required this.platform,
    this.techStack,
    this.bundleId,
    this.packageName,
    this.appId,
    this.bundleName,
    this.buildTemplateId,
    this.allowedChannels,
    this.idempotencyKey
  });

  factory CreatePlatformTargetRequest.fromJson(Map<String, dynamic> json) {
    return CreatePlatformTargetRequest(
      targetKey: (() {
        final value = json['targetKey']?.toString();
        if (value == null) {
          throw FormatException('CreatePlatformTargetRequest.targetKey is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('CreatePlatformTargetRequest.platform is required');
        }
        return value;
      })(),
      techStack: json['techStack']?.toString(),
      bundleId: json['bundleId']?.toString(),
      packageName: json['packageName']?.toString(),
      appId: json['appId']?.toString(),
      bundleName: json['bundleName']?.toString(),
      buildTemplateId: json['buildTemplateId']?.toString(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowedChannels']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'targetKey': targetKey,
      'platform': platform,
      'techStack': techStack,
      'bundleId': bundleId,
      'packageName': packageName,
      'appId': appId,
      'bundleName': bundleName,
      'buildTemplateId': buildTemplateId,
      'allowedChannels': allowedChannels?.map((item) => item).toList(),
      'idempotencyKey': idempotencyKey,
    };
  }
}

class PlatformTargetResponse {
  final String id;
  final String appId;
  final String targetKey;
  final String platform;
  final String techStack;
  final String? bundleId;
  final String? packageName;
  final String? appIdValue;
  final String? bundleName;
  final String? buildTemplateId;
  final List<String> allowedChannels;
  final String targetStatus;
  final String createdAt;
  final String updatedAt;
  final String version;

  PlatformTargetResponse({
    required this.id,
    required this.appId,
    required this.targetKey,
    required this.platform,
    required this.techStack,
    this.bundleId,
    this.packageName,
    this.appIdValue,
    this.bundleName,
    this.buildTemplateId,
    required this.allowedChannels,
    required this.targetStatus,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory PlatformTargetResponse.fromJson(Map<String, dynamic> json) {
    return PlatformTargetResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.appId is required');
        }
        return value;
      })(),
      targetKey: (() {
        final value = json['targetKey']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.targetKey is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.platform is required');
        }
        return value;
      })(),
      techStack: (() {
        final value = json['techStack']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.techStack is required');
        }
        return value;
      })(),
      bundleId: json['bundleId']?.toString(),
      packageName: json['packageName']?.toString(),
      appIdValue: json['appIdValue']?.toString(),
      bundleName: json['bundleName']?.toString(),
      buildTemplateId: json['buildTemplateId']?.toString(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowedChannels']);
        if (list == null) {
          throw FormatException('PlatformTargetResponse.allowedChannels is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      targetStatus: (() {
        final value = json['targetStatus']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.targetStatus is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'targetKey': targetKey,
      'platform': platform,
      'techStack': techStack,
      'bundleId': bundleId,
      'packageName': packageName,
      'appIdValue': appIdValue,
      'bundleName': bundleName,
      'buildTemplateId': buildTemplateId,
      'allowedChannels': allowedChannels.map((item) => item).toList(),
      'targetStatus': targetStatus,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateSourceRepositoryRequest {
  final String repoKey;
  final String repoProvider;
  final String repoUrl;
  final String? defaultBranch;
  final String? cloneMode;
  final String? credentialSecretRef;
  final String? idempotencyKey;

  CreateSourceRepositoryRequest({
    required this.repoKey,
    required this.repoProvider,
    required this.repoUrl,
    this.defaultBranch,
    this.cloneMode,
    this.credentialSecretRef,
    this.idempotencyKey
  });

  factory CreateSourceRepositoryRequest.fromJson(Map<String, dynamic> json) {
    return CreateSourceRepositoryRequest(
      repoKey: (() {
        final value = json['repoKey']?.toString();
        if (value == null) {
          throw FormatException('CreateSourceRepositoryRequest.repoKey is required');
        }
        return value;
      })(),
      repoProvider: (() {
        final value = json['repoProvider']?.toString();
        if (value == null) {
          throw FormatException('CreateSourceRepositoryRequest.repoProvider is required');
        }
        return value;
      })(),
      repoUrl: (() {
        final value = json['repoUrl']?.toString();
        if (value == null) {
          throw FormatException('CreateSourceRepositoryRequest.repoUrl is required');
        }
        return value;
      })(),
      defaultBranch: json['defaultBranch']?.toString(),
      cloneMode: json['cloneMode']?.toString(),
      credentialSecretRef: json['credentialSecretRef']?.toString(),
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'repoKey': repoKey,
      'repoProvider': repoProvider,
      'repoUrl': repoUrl,
      'defaultBranch': defaultBranch,
      'cloneMode': cloneMode,
      'credentialSecretRef': credentialSecretRef,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class SourceRepositoryResponse {
  final String id;
  final String appId;
  final String repoKey;
  final String repoProvider;
  final String repoUrl;
  final String defaultBranch;
  final String cloneMode;
  final String? credentialSecretRef;
  final String repoStatus;
  final String? lastErrorCode;
  final String createdAt;
  final String updatedAt;
  final String version;

  SourceRepositoryResponse({
    required this.id,
    required this.appId,
    required this.repoKey,
    required this.repoProvider,
    required this.repoUrl,
    required this.defaultBranch,
    required this.cloneMode,
    this.credentialSecretRef,
    required this.repoStatus,
    this.lastErrorCode,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory SourceRepositoryResponse.fromJson(Map<String, dynamic> json) {
    return SourceRepositoryResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.appId is required');
        }
        return value;
      })(),
      repoKey: (() {
        final value = json['repoKey']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.repoKey is required');
        }
        return value;
      })(),
      repoProvider: (() {
        final value = json['repoProvider']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.repoProvider is required');
        }
        return value;
      })(),
      repoUrl: (() {
        final value = json['repoUrl']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.repoUrl is required');
        }
        return value;
      })(),
      defaultBranch: (() {
        final value = json['defaultBranch']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.defaultBranch is required');
        }
        return value;
      })(),
      cloneMode: (() {
        final value = json['cloneMode']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.cloneMode is required');
        }
        return value;
      })(),
      credentialSecretRef: json['credentialSecretRef']?.toString(),
      repoStatus: (() {
        final value = json['repoStatus']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.repoStatus is required');
        }
        return value;
      })(),
      lastErrorCode: json['lastErrorCode']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoryResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'repoKey': repoKey,
      'repoProvider': repoProvider,
      'repoUrl': repoUrl,
      'defaultBranch': defaultBranch,
      'cloneMode': cloneMode,
      'credentialSecretRef': credentialSecretRef,
      'repoStatus': repoStatus,
      'lastErrorCode': lastErrorCode,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class UpdateAppSourceRequest {
  final String kind;
  final AppSourceGitInput? git;
  final AppSourceArchiveInput? archive;

  UpdateAppSourceRequest({
    required this.kind,
    this.git,
    this.archive
  });

  factory UpdateAppSourceRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAppSourceRequest(
      kind: (() {
        final value = json['kind']?.toString();
        if (value == null) {
          throw FormatException('UpdateAppSourceRequest.kind is required');
        }
        return value;
      })(),
      git: (() {
        final map = _sdkworkAsMap(json['git']);
        return map == null ? null : AppSourceGitInput.fromJson(map);
      })(),
      archive: (() {
        final map = _sdkworkAsMap(json['archive']);
        return map == null ? null : AppSourceArchiveInput.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'kind': kind,
      'git': git?.toJson(),
      'archive': archive?.toJson(),
    };
  }
}

class AppSourceGitInput {
  final String repoProvider;
  final String repoUrl;
  final String? repoRef;
  final String? subPath;
  final String? credentialSecretRef;
  final String? cloneMode;

  AppSourceGitInput({
    required this.repoProvider,
    required this.repoUrl,
    this.repoRef,
    this.subPath,
    this.credentialSecretRef,
    this.cloneMode
  });

  factory AppSourceGitInput.fromJson(Map<String, dynamic> json) {
    return AppSourceGitInput(
      repoProvider: (() {
        final value = json['repoProvider']?.toString();
        if (value == null) {
          throw FormatException('AppSourceGitInput.repoProvider is required');
        }
        return value;
      })(),
      repoUrl: (() {
        final value = json['repoUrl']?.toString();
        if (value == null) {
          throw FormatException('AppSourceGitInput.repoUrl is required');
        }
        return value;
      })(),
      repoRef: json['repoRef']?.toString(),
      subPath: json['subPath']?.toString(),
      credentialSecretRef: json['credentialSecretRef']?.toString(),
      cloneMode: json['cloneMode']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'repoProvider': repoProvider,
      'repoUrl': repoUrl,
      'repoRef': repoRef,
      'subPath': subPath,
      'credentialSecretRef': credentialSecretRef,
      'cloneMode': cloneMode,
    };
  }
}

class AppSourceArchiveInput {
  final String artifactId;

  AppSourceArchiveInput({
    required this.artifactId
  });

  factory AppSourceArchiveInput.fromJson(Map<String, dynamic> json) {
    return AppSourceArchiveInput(
      artifactId: (() {
        final value = json['artifactId']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveInput.artifactId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'artifactId': artifactId,
    };
  }
}

class AppSourceResponse {
  final String appId;
  final bool remixEnabled;
  final String? sourceKind;
  final String readiness;
  final String? readinessReason;
  final AppSourceGitResponse? git;
  final AppSourceArchiveResponse? archive;
  final String? updatedAt;
  final String? version;

  AppSourceResponse({
    required this.appId,
    required this.remixEnabled,
    this.sourceKind,
    required this.readiness,
    this.readinessReason,
    this.git,
    this.archive,
    this.updatedAt,
    this.version
  });

  factory AppSourceResponse.fromJson(Map<String, dynamic> json) {
    return AppSourceResponse(
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppSourceResponse.appId is required');
        }
        return value;
      })(),
      remixEnabled: (() {
        final value = json['remixEnabled'];
        if (value is! bool) {
          throw FormatException('AppSourceResponse.remixEnabled is required');
        }
        return value;
      })(),
      sourceKind: json['sourceKind']?.toString(),
      readiness: (() {
        final value = json['readiness']?.toString();
        if (value == null) {
          throw FormatException('AppSourceResponse.readiness is required');
        }
        return value;
      })(),
      readinessReason: json['readinessReason']?.toString(),
      git: (() {
        final map = _sdkworkAsMap(json['git']);
        return map == null ? null : AppSourceGitResponse.fromJson(map);
      })(),
      archive: (() {
        final map = _sdkworkAsMap(json['archive']);
        return map == null ? null : AppSourceArchiveResponse.fromJson(map);
      })(),
      updatedAt: json['updatedAt']?.toString(),
      version: json['version']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'appId': appId,
      'remixEnabled': remixEnabled,
      'sourceKind': sourceKind,
      'readiness': readiness,
      'readinessReason': readinessReason,
      'git': git?.toJson(),
      'archive': archive?.toJson(),
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class AppSourceGitResponse {
  final String repoProvider;
  final String repoUrl;
  final String repoRef;
  final String? subPath;
  final String cloneMode;
  final String? credentialSecretRef;
  final String repoStatus;
  final String? lastValidatedAt;
  final String? lastErrorCode;
  final String? lastErrorDescription;
  final bool? credentialsRequired;

  AppSourceGitResponse({
    required this.repoProvider,
    required this.repoUrl,
    required this.repoRef,
    this.subPath,
    required this.cloneMode,
    this.credentialSecretRef,
    required this.repoStatus,
    this.lastValidatedAt,
    this.lastErrorCode,
    this.lastErrorDescription,
    this.credentialsRequired
  });

  factory AppSourceGitResponse.fromJson(Map<String, dynamic> json) {
    return AppSourceGitResponse(
      repoProvider: (() {
        final value = json['repoProvider']?.toString();
        if (value == null) {
          throw FormatException('AppSourceGitResponse.repoProvider is required');
        }
        return value;
      })(),
      repoUrl: (() {
        final value = json['repoUrl']?.toString();
        if (value == null) {
          throw FormatException('AppSourceGitResponse.repoUrl is required');
        }
        return value;
      })(),
      repoRef: (() {
        final value = json['repoRef']?.toString();
        if (value == null) {
          throw FormatException('AppSourceGitResponse.repoRef is required');
        }
        return value;
      })(),
      subPath: json['subPath']?.toString(),
      cloneMode: (() {
        final value = json['cloneMode']?.toString();
        if (value == null) {
          throw FormatException('AppSourceGitResponse.cloneMode is required');
        }
        return value;
      })(),
      credentialSecretRef: json['credentialSecretRef']?.toString(),
      repoStatus: (() {
        final value = json['repoStatus']?.toString();
        if (value == null) {
          throw FormatException('AppSourceGitResponse.repoStatus is required');
        }
        return value;
      })(),
      lastValidatedAt: json['lastValidatedAt']?.toString(),
      lastErrorCode: json['lastErrorCode']?.toString(),
      lastErrorDescription: json['lastErrorDescription']?.toString(),
      credentialsRequired: json['credentialsRequired'] is bool ? json['credentialsRequired'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'repoProvider': repoProvider,
      'repoUrl': repoUrl,
      'repoRef': repoRef,
      'subPath': subPath,
      'cloneMode': cloneMode,
      'credentialSecretRef': credentialSecretRef,
      'repoStatus': repoStatus,
      'lastValidatedAt': lastValidatedAt,
      'lastErrorCode': lastErrorCode,
      'lastErrorDescription': lastErrorDescription,
      'credentialsRequired': credentialsRequired,
    };
  }
}

class AppSourceArchiveResponse {
  final String artifactId;
  final String uploadSessionId;
  final int packageType;
  final String fileName;
  final String contentType;
  final String contentLength;
  final String? checksumSha256;
  final String driveNodeId;
  final String? driveSpaceId;
  final String createdAt;

  AppSourceArchiveResponse({
    required this.artifactId,
    required this.uploadSessionId,
    required this.packageType,
    required this.fileName,
    required this.contentType,
    required this.contentLength,
    this.checksumSha256,
    required this.driveNodeId,
    this.driveSpaceId,
    required this.createdAt
  });

  factory AppSourceArchiveResponse.fromJson(Map<String, dynamic> json) {
    return AppSourceArchiveResponse(
      artifactId: (() {
        final value = json['artifactId']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveResponse.artifactId is required');
        }
        return value;
      })(),
      uploadSessionId: (() {
        final value = json['uploadSessionId']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveResponse.uploadSessionId is required');
        }
        return value;
      })(),
      packageType: (() {
        final value = json['packageType'];
        if (value is! int) {
          throw FormatException('AppSourceArchiveResponse.packageType is required');
        }
        return value;
      })(),
      fileName: (() {
        final value = json['fileName']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveResponse.fileName is required');
        }
        return value;
      })(),
      contentType: (() {
        final value = json['contentType']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveResponse.contentType is required');
        }
        return value;
      })(),
      contentLength: (() {
        final value = json['contentLength']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveResponse.contentLength is required');
        }
        return value;
      })(),
      checksumSha256: json['checksumSha256']?.toString(),
      driveNodeId: (() {
        final value = json['driveNodeId']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveResponse.driveNodeId is required');
        }
        return value;
      })(),
      driveSpaceId: json['driveSpaceId']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppSourceArchiveResponse.createdAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'artifactId': artifactId,
      'uploadSessionId': uploadSessionId,
      'packageType': packageType,
      'fileName': fileName,
      'contentType': contentType,
      'contentLength': contentLength,
      'checksumSha256': checksumSha256,
      'driveNodeId': driveNodeId,
      'driveSpaceId': driveSpaceId,
      'createdAt': createdAt,
    };
  }
}

class UpdateAppRemixRequest {
  final bool enabled;

  UpdateAppRemixRequest({
    required this.enabled
  });

  factory UpdateAppRemixRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAppRemixRequest(
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('UpdateAppRemixRequest.enabled is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'enabled': enabled,
    };
  }
}

class AppRemixResponse {
  final String appId;
  final bool remixEnabled;
  final String? sourceKind;
  final String readiness;
  final String? readinessReason;
  final AppRemixDownloadResponse? download;
  final String? updatedAt;
  final String? version;

  AppRemixResponse({
    required this.appId,
    required this.remixEnabled,
    this.sourceKind,
    required this.readiness,
    this.readinessReason,
    this.download,
    this.updatedAt,
    this.version
  });

  factory AppRemixResponse.fromJson(Map<String, dynamic> json) {
    return AppRemixResponse(
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppRemixResponse.appId is required');
        }
        return value;
      })(),
      remixEnabled: (() {
        final value = json['remixEnabled'];
        if (value is! bool) {
          throw FormatException('AppRemixResponse.remixEnabled is required');
        }
        return value;
      })(),
      sourceKind: json['sourceKind']?.toString(),
      readiness: (() {
        final value = json['readiness']?.toString();
        if (value == null) {
          throw FormatException('AppRemixResponse.readiness is required');
        }
        return value;
      })(),
      readinessReason: json['readinessReason']?.toString(),
      download: (() {
        final map = _sdkworkAsMap(json['download']);
        return map == null ? null : AppRemixDownloadResponse.fromJson(map);
      })(),
      updatedAt: json['updatedAt']?.toString(),
      version: json['version']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'appId': appId,
      'remixEnabled': remixEnabled,
      'sourceKind': sourceKind,
      'readiness': readiness,
      'readinessReason': readinessReason,
      'download': download?.toJson(),
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class AppRemixDownloadResponse {
  final String mode;
  final AppSourceGitResponse? git;
  final AppSourceArchiveResponse? archive;

  AppRemixDownloadResponse({
    required this.mode,
    this.git,
    this.archive
  });

  factory AppRemixDownloadResponse.fromJson(Map<String, dynamic> json) {
    return AppRemixDownloadResponse(
      mode: (() {
        final value = json['mode']?.toString();
        if (value == null) {
          throw FormatException('AppRemixDownloadResponse.mode is required');
        }
        return value;
      })(),
      git: (() {
        final map = _sdkworkAsMap(json['git']);
        return map == null ? null : AppSourceGitResponse.fromJson(map);
      })(),
      archive: (() {
        final map = _sdkworkAsMap(json['archive']);
        return map == null ? null : AppSourceArchiveResponse.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'mode': mode,
      'git': git?.toJson(),
      'archive': archive?.toJson(),
    };
  }
}

class CreateBuildTemplateRequest {
  final String templateName;
  final String templateVersion;
  final String platform;
  final String? techStack;
  final Map<String, dynamic>? toolchain;
  final List<String>? commands;
  final List<String>? artifactOutputs;
  final Map<String, dynamic>? qualityGates;
  final String? idempotencyKey;

  CreateBuildTemplateRequest({
    required this.templateName,
    required this.templateVersion,
    required this.platform,
    this.techStack,
    this.toolchain,
    this.commands,
    this.artifactOutputs,
    this.qualityGates,
    this.idempotencyKey
  });

  factory CreateBuildTemplateRequest.fromJson(Map<String, dynamic> json) {
    return CreateBuildTemplateRequest(
      templateName: (() {
        final value = json['templateName']?.toString();
        if (value == null) {
          throw FormatException('CreateBuildTemplateRequest.templateName is required');
        }
        return value;
      })(),
      templateVersion: (() {
        final value = json['templateVersion']?.toString();
        if (value == null) {
          throw FormatException('CreateBuildTemplateRequest.templateVersion is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('CreateBuildTemplateRequest.platform is required');
        }
        return value;
      })(),
      techStack: json['techStack']?.toString(),
      toolchain: _sdkworkAsMap(json['toolchain']),
      commands: (() {
        final list = _sdkworkAsList(json['commands']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      artifactOutputs: (() {
        final list = _sdkworkAsList(json['artifactOutputs']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      qualityGates: _sdkworkAsMap(json['qualityGates']),
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'templateName': templateName,
      'templateVersion': templateVersion,
      'platform': platform,
      'techStack': techStack,
      'toolchain': toolchain,
      'commands': commands?.map((item) => item).toList(),
      'artifactOutputs': artifactOutputs?.map((item) => item).toList(),
      'qualityGates': qualityGates,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class BuildTemplateResponse {
  final String id;
  final String templateName;
  final String templateVersion;
  final String platform;
  final String techStack;
  final Map<String, dynamic>? toolchain;
  final List<String>? commands;
  final List<String>? artifactOutputs;
  final Map<String, dynamic>? qualityGates;
  final String templateStatus;
  final String createdAt;
  final String updatedAt;
  final String version;

  BuildTemplateResponse({
    required this.id,
    required this.templateName,
    required this.templateVersion,
    required this.platform,
    required this.techStack,
    this.toolchain,
    this.commands,
    this.artifactOutputs,
    this.qualityGates,
    required this.templateStatus,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory BuildTemplateResponse.fromJson(Map<String, dynamic> json) {
    return BuildTemplateResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.id is required');
        }
        return value;
      })(),
      templateName: (() {
        final value = json['templateName']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.templateName is required');
        }
        return value;
      })(),
      templateVersion: (() {
        final value = json['templateVersion']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.templateVersion is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.platform is required');
        }
        return value;
      })(),
      techStack: (() {
        final value = json['techStack']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.techStack is required');
        }
        return value;
      })(),
      toolchain: _sdkworkAsMap(json['toolchain']),
      commands: (() {
        final list = _sdkworkAsList(json['commands']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      artifactOutputs: (() {
        final list = _sdkworkAsList(json['artifactOutputs']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      qualityGates: _sdkworkAsMap(json['qualityGates']),
      templateStatus: (() {
        final value = json['templateStatus']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.templateStatus is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplateResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'templateName': templateName,
      'templateVersion': templateVersion,
      'platform': platform,
      'techStack': techStack,
      'toolchain': toolchain,
      'commands': commands?.map((item) => item).toList(),
      'artifactOutputs': artifactOutputs?.map((item) => item).toList(),
      'qualityGates': qualityGates,
      'templateStatus': templateStatus,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateBuildRequest {
  final String platformTargetId;
  final String? sourceRepositoryId;
  final String? sourceRef;
  final String? templateId;
  final String? semanticVersion;
  final String idempotencyKey;

  CreateBuildRequest({
    required this.platformTargetId,
    this.sourceRepositoryId,
    this.sourceRef,
    this.templateId,
    this.semanticVersion,
    required this.idempotencyKey
  });

  factory CreateBuildRequest.fromJson(Map<String, dynamic> json) {
    return CreateBuildRequest(
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('CreateBuildRequest.platformTargetId is required');
        }
        return value;
      })(),
      sourceRepositoryId: json['sourceRepositoryId']?.toString(),
      sourceRef: json['sourceRef']?.toString(),
      templateId: json['templateId']?.toString(),
      semanticVersion: json['semanticVersion']?.toString(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('CreateBuildRequest.idempotencyKey is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'platformTargetId': platformTargetId,
      'sourceRepositoryId': sourceRepositoryId,
      'sourceRef': sourceRef,
      'templateId': templateId,
      'semanticVersion': semanticVersion,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class BuildResponse {
  final String id;
  final String appId;
  final String platformTargetId;
  final String? templateId;
  final String buildNumber;
  final String? sourceRepositoryId;
  final String? sourceRef;
  final Map<String, dynamic>? sourceSnapshot;
  final String buildStatus;
  final String? logRef;
  final String? producedPackageId;
  final Map<String, dynamic>? qualityGate;
  final String? runnerNodeUuid;
  final String? errorCode;
  final String? startedAt;
  final String? finishedAt;
  final String? durationMs;
  final String createdAt;
  final String updatedAt;
  final String version;

  BuildResponse({
    required this.id,
    required this.appId,
    required this.platformTargetId,
    this.templateId,
    required this.buildNumber,
    this.sourceRepositoryId,
    this.sourceRef,
    this.sourceSnapshot,
    required this.buildStatus,
    this.logRef,
    this.producedPackageId,
    this.qualityGate,
    this.runnerNodeUuid,
    this.errorCode,
    this.startedAt,
    this.finishedAt,
    this.durationMs,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory BuildResponse.fromJson(Map<String, dynamic> json) {
    return BuildResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.appId is required');
        }
        return value;
      })(),
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.platformTargetId is required');
        }
        return value;
      })(),
      templateId: json['templateId']?.toString(),
      buildNumber: (() {
        final value = json['buildNumber']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.buildNumber is required');
        }
        return value;
      })(),
      sourceRepositoryId: json['sourceRepositoryId']?.toString(),
      sourceRef: json['sourceRef']?.toString(),
      sourceSnapshot: _sdkworkAsMap(json['sourceSnapshot']),
      buildStatus: (() {
        final value = json['buildStatus']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.buildStatus is required');
        }
        return value;
      })(),
      logRef: json['logRef']?.toString(),
      producedPackageId: json['producedPackageId']?.toString(),
      qualityGate: _sdkworkAsMap(json['qualityGate']),
      runnerNodeUuid: json['runnerNodeUuid']?.toString(),
      errorCode: json['errorCode']?.toString(),
      startedAt: json['startedAt']?.toString(),
      finishedAt: json['finishedAt']?.toString(),
      durationMs: json['durationMs']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('BuildResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'platformTargetId': platformTargetId,
      'templateId': templateId,
      'buildNumber': buildNumber,
      'sourceRepositoryId': sourceRepositoryId,
      'sourceRef': sourceRef,
      'sourceSnapshot': sourceSnapshot,
      'buildStatus': buildStatus,
      'logRef': logRef,
      'producedPackageId': producedPackageId,
      'qualityGate': qualityGate,
      'runnerNodeUuid': runnerNodeUuid,
      'errorCode': errorCode,
      'startedAt': startedAt,
      'finishedAt': finishedAt,
      'durationMs': durationMs,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class UpdateBuildStateRequest {
  final String buildStatus;
  final String runnerNodeUuid;
  final String? runnerVersion;
  final String? logRef;
  final Map<String, dynamic>? sourceSnapshot;
  final Map<String, dynamic>? qualityGate;
  final String? errorCode;
  final String? startedAt;
  final String? finishedAt;

  UpdateBuildStateRequest({
    required this.buildStatus,
    required this.runnerNodeUuid,
    this.runnerVersion,
    this.logRef,
    this.sourceSnapshot,
    this.qualityGate,
    this.errorCode,
    this.startedAt,
    this.finishedAt
  });

  factory UpdateBuildStateRequest.fromJson(Map<String, dynamic> json) {
    return UpdateBuildStateRequest(
      buildStatus: (() {
        final value = json['buildStatus']?.toString();
        if (value == null) {
          throw FormatException('UpdateBuildStateRequest.buildStatus is required');
        }
        return value;
      })(),
      runnerNodeUuid: (() {
        final value = json['runnerNodeUuid']?.toString();
        if (value == null) {
          throw FormatException('UpdateBuildStateRequest.runnerNodeUuid is required');
        }
        return value;
      })(),
      runnerVersion: json['runnerVersion']?.toString(),
      logRef: json['logRef']?.toString(),
      sourceSnapshot: _sdkworkAsMap(json['sourceSnapshot']),
      qualityGate: _sdkworkAsMap(json['qualityGate']),
      errorCode: json['errorCode']?.toString(),
      startedAt: json['startedAt']?.toString(),
      finishedAt: json['finishedAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'buildStatus': buildStatus,
      'runnerNodeUuid': runnerNodeUuid,
      'runnerVersion': runnerVersion,
      'logRef': logRef,
      'sourceSnapshot': sourceSnapshot,
      'qualityGate': qualityGate,
      'errorCode': errorCode,
      'startedAt': startedAt,
      'finishedAt': finishedAt,
    };
  }
}

class RegisterPackageRequest {
  final String platformTargetId;
  final String buildId;
  final String packageFormat;
  final String semanticVersion;
  final String packageSizeBytes;
  final String checksumSha256;
  final String manifestSha256;
  final String? runtimeReference;
  final String driveNodeId;
  final String? driveNodeVersionId;
  final String? driveSpaceId;
  final String? signingIdentityId;
  final String? minPlatformVersion;
  final List<String>? architectures;
  final Map<String, dynamic>? bundleIdentity;
  final Map<String, dynamic>? validationReport;
  final String? idempotencyKey;

  RegisterPackageRequest({
    required this.platformTargetId,
    required this.buildId,
    required this.packageFormat,
    required this.semanticVersion,
    required this.packageSizeBytes,
    required this.checksumSha256,
    required this.manifestSha256,
    this.runtimeReference,
    required this.driveNodeId,
    this.driveNodeVersionId,
    this.driveSpaceId,
    this.signingIdentityId,
    this.minPlatformVersion,
    this.architectures,
    this.bundleIdentity,
    this.validationReport,
    this.idempotencyKey
  });

  factory RegisterPackageRequest.fromJson(Map<String, dynamic> json) {
    return RegisterPackageRequest(
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.platformTargetId is required');
        }
        return value;
      })(),
      buildId: (() {
        final value = json['buildId']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.buildId is required');
        }
        return value;
      })(),
      packageFormat: (() {
        final value = json['packageFormat']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.packageFormat is required');
        }
        return value;
      })(),
      semanticVersion: (() {
        final value = json['semanticVersion']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.semanticVersion is required');
        }
        return value;
      })(),
      packageSizeBytes: (() {
        final value = json['packageSizeBytes']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.packageSizeBytes is required');
        }
        return value;
      })(),
      checksumSha256: (() {
        final value = json['checksumSha256']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.checksumSha256 is required');
        }
        return value;
      })(),
      manifestSha256: (() {
        final value = json['manifestSha256']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.manifestSha256 is required');
        }
        return value;
      })(),
      runtimeReference: json['runtimeReference']?.toString(),
      driveNodeId: (() {
        final value = json['driveNodeId']?.toString();
        if (value == null) {
          throw FormatException('RegisterPackageRequest.driveNodeId is required');
        }
        return value;
      })(),
      driveNodeVersionId: json['driveNodeVersionId']?.toString(),
      driveSpaceId: json['driveSpaceId']?.toString(),
      signingIdentityId: json['signingIdentityId']?.toString(),
      minPlatformVersion: json['minPlatformVersion']?.toString(),
      architectures: (() {
        final list = _sdkworkAsList(json['architectures']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      bundleIdentity: _sdkworkAsMap(json['bundleIdentity']),
      validationReport: _sdkworkAsMap(json['validationReport']),
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'platformTargetId': platformTargetId,
      'buildId': buildId,
      'packageFormat': packageFormat,
      'semanticVersion': semanticVersion,
      'packageSizeBytes': packageSizeBytes,
      'checksumSha256': checksumSha256,
      'manifestSha256': manifestSha256,
      'runtimeReference': runtimeReference,
      'driveNodeId': driveNodeId,
      'driveNodeVersionId': driveNodeVersionId,
      'driveSpaceId': driveSpaceId,
      'signingIdentityId': signingIdentityId,
      'minPlatformVersion': minPlatformVersion,
      'architectures': architectures?.map((item) => item).toList(),
      'bundleIdentity': bundleIdentity,
      'validationReport': validationReport,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class PackageResponse {
  final String id;
  final String appId;
  final String platformTargetId;
  final String buildId;
  final String packageFormat;
  final String semanticVersion;
  final String packageSizeBytes;
  final String checksumSha256;
  final String manifestSha256;
  final String? runtimeReference;
  final String? driveNodeId;
  final String? driveNodeVersionId;
  final String? signingIdentityId;
  final String? minPlatformVersion;
  final List<String>? architectures;
  final String packageStatus;
  final String createdAt;
  final String updatedAt;
  final String version;

  PackageResponse({
    required this.id,
    required this.appId,
    required this.platformTargetId,
    required this.buildId,
    required this.packageFormat,
    required this.semanticVersion,
    required this.packageSizeBytes,
    required this.checksumSha256,
    required this.manifestSha256,
    this.runtimeReference,
    this.driveNodeId,
    this.driveNodeVersionId,
    this.signingIdentityId,
    this.minPlatformVersion,
    this.architectures,
    required this.packageStatus,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory PackageResponse.fromJson(Map<String, dynamic> json) {
    return PackageResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.appId is required');
        }
        return value;
      })(),
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.platformTargetId is required');
        }
        return value;
      })(),
      buildId: (() {
        final value = json['buildId']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.buildId is required');
        }
        return value;
      })(),
      packageFormat: (() {
        final value = json['packageFormat']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.packageFormat is required');
        }
        return value;
      })(),
      semanticVersion: (() {
        final value = json['semanticVersion']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.semanticVersion is required');
        }
        return value;
      })(),
      packageSizeBytes: (() {
        final value = json['packageSizeBytes']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.packageSizeBytes is required');
        }
        return value;
      })(),
      checksumSha256: (() {
        final value = json['checksumSha256']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.checksumSha256 is required');
        }
        return value;
      })(),
      manifestSha256: (() {
        final value = json['manifestSha256']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.manifestSha256 is required');
        }
        return value;
      })(),
      runtimeReference: json['runtimeReference']?.toString(),
      driveNodeId: json['driveNodeId']?.toString(),
      driveNodeVersionId: json['driveNodeVersionId']?.toString(),
      signingIdentityId: json['signingIdentityId']?.toString(),
      minPlatformVersion: json['minPlatformVersion']?.toString(),
      architectures: (() {
        final list = _sdkworkAsList(json['architectures']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      packageStatus: (() {
        final value = json['packageStatus']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.packageStatus is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('PackageResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'platformTargetId': platformTargetId,
      'buildId': buildId,
      'packageFormat': packageFormat,
      'semanticVersion': semanticVersion,
      'packageSizeBytes': packageSizeBytes,
      'checksumSha256': checksumSha256,
      'manifestSha256': manifestSha256,
      'runtimeReference': runtimeReference,
      'driveNodeId': driveNodeId,
      'driveNodeVersionId': driveNodeVersionId,
      'signingIdentityId': signingIdentityId,
      'minPlatformVersion': minPlatformVersion,
      'architectures': architectures?.map((item) => item).toList(),
      'packageStatus': packageStatus,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateAppReleaseRequest {
  final String platformTargetId;
  final String packageId;
  final String semanticVersion;
  final Map<String, dynamic>? releaseNotes;
  final String? releaseStatus;
  final String idempotencyKey;

  CreateAppReleaseRequest({
    required this.platformTargetId,
    required this.packageId,
    required this.semanticVersion,
    this.releaseNotes,
    this.releaseStatus,
    required this.idempotencyKey
  });

  factory CreateAppReleaseRequest.fromJson(Map<String, dynamic> json) {
    return CreateAppReleaseRequest(
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('CreateAppReleaseRequest.platformTargetId is required');
        }
        return value;
      })(),
      packageId: (() {
        final value = json['packageId']?.toString();
        if (value == null) {
          throw FormatException('CreateAppReleaseRequest.packageId is required');
        }
        return value;
      })(),
      semanticVersion: (() {
        final value = json['semanticVersion']?.toString();
        if (value == null) {
          throw FormatException('CreateAppReleaseRequest.semanticVersion is required');
        }
        return value;
      })(),
      releaseNotes: _sdkworkAsMap(json['releaseNotes']),
      releaseStatus: json['releaseStatus']?.toString(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('CreateAppReleaseRequest.idempotencyKey is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'platformTargetId': platformTargetId,
      'packageId': packageId,
      'semanticVersion': semanticVersion,
      'releaseNotes': releaseNotes,
      'releaseStatus': releaseStatus,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class CreateChannelReleaseRequest {
  final String environment;
  final String resourceLinkId;
  final String channel;
  final String accessMode;
  final String? templateId;
  final String? providerVersion;
  final Map<String, dynamic>? extJson;

  CreateChannelReleaseRequest({
    required this.environment,
    required this.resourceLinkId,
    required this.channel,
    required this.accessMode,
    this.templateId,
    this.providerVersion,
    this.extJson
  });

  factory CreateChannelReleaseRequest.fromJson(Map<String, dynamic> json) {
    return CreateChannelReleaseRequest(
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelReleaseRequest.environment is required');
        }
        return value;
      })(),
      resourceLinkId: (() {
        final value = json['resourceLinkId']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelReleaseRequest.resourceLinkId is required');
        }
        return value;
      })(),
      channel: (() {
        final value = json['channel']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelReleaseRequest.channel is required');
        }
        return value;
      })(),
      accessMode: (() {
        final value = json['accessMode']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelReleaseRequest.accessMode is required');
        }
        return value;
      })(),
      templateId: json['templateId']?.toString(),
      providerVersion: json['providerVersion']?.toString(),
      extJson: _sdkworkAsMap(json['extJson'])
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'environment': environment,
      'resourceLinkId': resourceLinkId,
      'channel': channel,
      'accessMode': accessMode,
      'templateId': templateId,
      'providerVersion': providerVersion,
      'extJson': extJson,
    };
  }
}

class TransitionChannelReleaseRequest {
  final String expectedVersion;
  final String releaseStatus;
  final String? commitId;
  final String? auditId;
  final String? errorCode;

  TransitionChannelReleaseRequest({
    required this.expectedVersion,
    required this.releaseStatus,
    this.commitId,
    this.auditId,
    this.errorCode
  });

  factory TransitionChannelReleaseRequest.fromJson(Map<String, dynamic> json) {
    return TransitionChannelReleaseRequest(
      expectedVersion: (() {
        final value = json['expectedVersion']?.toString();
        if (value == null) {
          throw FormatException('TransitionChannelReleaseRequest.expectedVersion is required');
        }
        return value;
      })(),
      releaseStatus: (() {
        final value = json['releaseStatus']?.toString();
        if (value == null) {
          throw FormatException('TransitionChannelReleaseRequest.releaseStatus is required');
        }
        return value;
      })(),
      commitId: json['commitId']?.toString(),
      auditId: json['auditId']?.toString(),
      errorCode: json['errorCode']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'expectedVersion': expectedVersion,
      'releaseStatus': releaseStatus,
      'commitId': commitId,
      'auditId': auditId,
      'errorCode': errorCode,
    };
  }
}

class ChannelReleasePublishCommandRequest {
  final String action;
  final String authorizationId;
  final String? templateId;
  final String? providerVersion;
  final Map<String, dynamic>? extJson;
  final String? targetVersion;
  final int? grayPercentage;
  final List<Map<String, dynamic>>? items;
  final String? domainAction;
  final List<String>? domains;
  final Map<String, dynamic>? privacy;
  final String? providerAppId;
  final String? projectDir;
  final String? privateKeyPath;
  final int? robot;

  ChannelReleasePublishCommandRequest({
    required this.action,
    required this.authorizationId,
    this.templateId,
    this.providerVersion,
    this.extJson,
    this.targetVersion,
    this.grayPercentage,
    this.items,
    this.domainAction,
    this.domains,
    this.privacy,
    this.providerAppId,
    this.projectDir,
    this.privateKeyPath,
    this.robot
  });

  factory ChannelReleasePublishCommandRequest.fromJson(Map<String, dynamic> json) {
    return ChannelReleasePublishCommandRequest(
      action: (() {
        final value = json['action']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleasePublishCommandRequest.action is required');
        }
        return value;
      })(),
      authorizationId: (() {
        final value = json['authorizationId']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleasePublishCommandRequest.authorizationId is required');
        }
        return value;
      })(),
      templateId: json['templateId']?.toString(),
      providerVersion: json['providerVersion']?.toString(),
      extJson: _sdkworkAsMap(json['extJson']),
      targetVersion: json['targetVersion']?.toString(),
      grayPercentage: json['grayPercentage'] is int ? json['grayPercentage'] : null,
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => _sdkworkAsMap(item))
            .whereType<Map<String, dynamic>>()
            .toList();
      })(),
      domainAction: json['domainAction']?.toString(),
      domains: (() {
        final list = _sdkworkAsList(json['domains']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      privacy: _sdkworkAsMap(json['privacy']),
      providerAppId: json['providerAppId']?.toString(),
      projectDir: json['projectDir']?.toString(),
      privateKeyPath: json['privateKeyPath']?.toString(),
      robot: json['robot'] is int ? json['robot'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'action': action,
      'authorizationId': authorizationId,
      'templateId': templateId,
      'providerVersion': providerVersion,
      'extJson': extJson,
      'targetVersion': targetVersion,
      'grayPercentage': grayPercentage,
      'items': items?.map((item) => item).toList(),
      'domainAction': domainAction,
      'domains': domains?.map((item) => item).toList(),
      'privacy': privacy,
      'providerAppId': providerAppId,
      'projectDir': projectDir,
      'privateKeyPath': privateKeyPath,
      'robot': robot,
    };
  }
}

class CreateChannelDirectUploadPlanRequest {
  final String providerAppId;
  final String projectDir;
  final String privateKeyPath;
  final String version;
  final String description;
  final int? robot;

  CreateChannelDirectUploadPlanRequest({
    required this.providerAppId,
    required this.projectDir,
    required this.privateKeyPath,
    required this.version,
    required this.description,
    this.robot
  });

  factory CreateChannelDirectUploadPlanRequest.fromJson(Map<String, dynamic> json) {
    return CreateChannelDirectUploadPlanRequest(
      providerAppId: (() {
        final value = json['providerAppId']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelDirectUploadPlanRequest.providerAppId is required');
        }
        return value;
      })(),
      projectDir: (() {
        final value = json['projectDir']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelDirectUploadPlanRequest.projectDir is required');
        }
        return value;
      })(),
      privateKeyPath: (() {
        final value = json['privateKeyPath']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelDirectUploadPlanRequest.privateKeyPath is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelDirectUploadPlanRequest.version is required');
        }
        return value;
      })(),
      description: (() {
        final value = json['description']?.toString();
        if (value == null) {
          throw FormatException('CreateChannelDirectUploadPlanRequest.description is required');
        }
        return value;
      })(),
      robot: json['robot'] is int ? json['robot'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'providerAppId': providerAppId,
      'projectDir': projectDir,
      'privateKeyPath': privateKeyPath,
      'version': version,
      'description': description,
      'robot': robot,
    };
  }
}

class ChannelDirectUploadPlan {
  final String program;
  final List<String> args;

  ChannelDirectUploadPlan({
    required this.program,
    required this.args
  });

  factory ChannelDirectUploadPlan.fromJson(Map<String, dynamic> json) {
    return ChannelDirectUploadPlan(
      program: (() {
        final value = json['program']?.toString();
        if (value == null) {
          throw FormatException('ChannelDirectUploadPlan.program is required');
        }
        return value;
      })(),
      args: (() {
        final list = _sdkworkAsList(json['args']);
        if (list == null) {
          throw FormatException('ChannelDirectUploadPlan.args is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'program': program,
      'args': args.map((item) => item).toList(),
    };
  }
}

class ChannelReleaseResponse {
  final String id;
  final String appId;
  final String environment;
  final String channel;
  final String accessMode;
  final String? providerVersion;
  final String? templateId;
  final String? commitId;
  final String? auditId;
  final String releaseStatus;
  final int grayPercentage;
  final String? rollbackOfReleaseId;
  final String? errorCode;
  final String? submittedAt;
  final String? releasedAt;
  final String createdAt;
  final String updatedAt;
  final String version;

  ChannelReleaseResponse({
    required this.id,
    required this.appId,
    required this.environment,
    required this.channel,
    required this.accessMode,
    this.providerVersion,
    this.templateId,
    this.commitId,
    this.auditId,
    required this.releaseStatus,
    required this.grayPercentage,
    this.rollbackOfReleaseId,
    this.errorCode,
    this.submittedAt,
    this.releasedAt,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory ChannelReleaseResponse.fromJson(Map<String, dynamic> json) {
    return ChannelReleaseResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.appId is required');
        }
        return value;
      })(),
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.environment is required');
        }
        return value;
      })(),
      channel: (() {
        final value = json['channel']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.channel is required');
        }
        return value;
      })(),
      accessMode: (() {
        final value = json['accessMode']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.accessMode is required');
        }
        return value;
      })(),
      providerVersion: json['providerVersion']?.toString(),
      templateId: json['templateId']?.toString(),
      commitId: json['commitId']?.toString(),
      auditId: json['auditId']?.toString(),
      releaseStatus: (() {
        final value = json['releaseStatus']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.releaseStatus is required');
        }
        return value;
      })(),
      grayPercentage: (() {
        final value = json['grayPercentage'];
        if (value is! int) {
          throw FormatException('ChannelReleaseResponse.grayPercentage is required');
        }
        return value;
      })(),
      rollbackOfReleaseId: json['rollbackOfReleaseId']?.toString(),
      errorCode: json['errorCode']?.toString(),
      submittedAt: json['submittedAt']?.toString(),
      releasedAt: json['releasedAt']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleaseResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'environment': environment,
      'channel': channel,
      'accessMode': accessMode,
      'providerVersion': providerVersion,
      'templateId': templateId,
      'commitId': commitId,
      'auditId': auditId,
      'releaseStatus': releaseStatus,
      'grayPercentage': grayPercentage,
      'rollbackOfReleaseId': rollbackOfReleaseId,
      'errorCode': errorCode,
      'submittedAt': submittedAt,
      'releasedAt': releasedAt,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class AppReleaseResponse {
  final String id;
  final String appId;
  final String platformTargetId;
  final String packageId;
  final String semanticVersion;
  final String buildNumber;
  final String releaseStatus;
  final Map<String, dynamic>? releaseNotes;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppReleaseResponse({
    required this.id,
    required this.appId,
    required this.platformTargetId,
    required this.packageId,
    required this.semanticVersion,
    required this.buildNumber,
    required this.releaseStatus,
    this.releaseNotes,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppReleaseResponse.fromJson(Map<String, dynamic> json) {
    return AppReleaseResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.appId is required');
        }
        return value;
      })(),
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.platformTargetId is required');
        }
        return value;
      })(),
      packageId: (() {
        final value = json['packageId']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.packageId is required');
        }
        return value;
      })(),
      semanticVersion: (() {
        final value = json['semanticVersion']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.semanticVersion is required');
        }
        return value;
      })(),
      buildNumber: (() {
        final value = json['buildNumber']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.buildNumber is required');
        }
        return value;
      })(),
      releaseStatus: (() {
        final value = json['releaseStatus']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.releaseStatus is required');
        }
        return value;
      })(),
      releaseNotes: _sdkworkAsMap(json['releaseNotes']),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppReleaseResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'platformTargetId': platformTargetId,
      'packageId': packageId,
      'semanticVersion': semanticVersion,
      'buildNumber': buildNumber,
      'releaseStatus': releaseStatus,
      'releaseNotes': releaseNotes,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class PromoteChannelRequest {
  final String releaseId;
  final String? strategy;
  final int? percentage;
  final String? idempotencyKey;

  PromoteChannelRequest({
    required this.releaseId,
    this.strategy,
    this.percentage,
    this.idempotencyKey
  });

  factory PromoteChannelRequest.fromJson(Map<String, dynamic> json) {
    return PromoteChannelRequest(
      releaseId: (() {
        final value = json['releaseId']?.toString();
        if (value == null) {
          throw FormatException('PromoteChannelRequest.releaseId is required');
        }
        return value;
      })(),
      strategy: json['strategy']?.toString(),
      percentage: json['percentage'] is int ? json['percentage'] : null,
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'releaseId': releaseId,
      'strategy': strategy,
      'percentage': percentage,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class ChannelResponse {
  final String id;
  final String appId;
  final String platformTargetId;
  final String channelKey;
  final String? currentReleaseId;
  final String? currentReleaseVersion;
  final String channelStatus;
  final String updatedAt;
  final String version;

  ChannelResponse({
    required this.id,
    required this.appId,
    required this.platformTargetId,
    required this.channelKey,
    this.currentReleaseId,
    this.currentReleaseVersion,
    required this.channelStatus,
    required this.updatedAt,
    required this.version
  });

  factory ChannelResponse.fromJson(Map<String, dynamic> json) {
    return ChannelResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('ChannelResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('ChannelResponse.appId is required');
        }
        return value;
      })(),
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('ChannelResponse.platformTargetId is required');
        }
        return value;
      })(),
      channelKey: (() {
        final value = json['channelKey']?.toString();
        if (value == null) {
          throw FormatException('ChannelResponse.channelKey is required');
        }
        return value;
      })(),
      currentReleaseId: json['currentReleaseId']?.toString(),
      currentReleaseVersion: json['currentReleaseVersion']?.toString(),
      channelStatus: (() {
        final value = json['channelStatus']?.toString();
        if (value == null) {
          throw FormatException('ChannelResponse.channelStatus is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('ChannelResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('ChannelResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'platformTargetId': platformTargetId,
      'channelKey': channelKey,
      'currentReleaseId': currentReleaseId,
      'currentReleaseVersion': currentReleaseVersion,
      'channelStatus': channelStatus,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class ChannelRolloutResponse {
  final String id;
  final String channelId;
  final String releaseId;
  final String releaseVersion;
  final String strategy;
  final int? percentage;
  final String rolloutStatus;
  final String? supersedesRolloutId;
  final String requestedAt;
  final String? completedAt;

  ChannelRolloutResponse({
    required this.id,
    required this.channelId,
    required this.releaseId,
    required this.releaseVersion,
    required this.strategy,
    this.percentage,
    required this.rolloutStatus,
    this.supersedesRolloutId,
    required this.requestedAt,
    this.completedAt
  });

  factory ChannelRolloutResponse.fromJson(Map<String, dynamic> json) {
    return ChannelRolloutResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('ChannelRolloutResponse.id is required');
        }
        return value;
      })(),
      channelId: (() {
        final value = json['channelId']?.toString();
        if (value == null) {
          throw FormatException('ChannelRolloutResponse.channelId is required');
        }
        return value;
      })(),
      releaseId: (() {
        final value = json['releaseId']?.toString();
        if (value == null) {
          throw FormatException('ChannelRolloutResponse.releaseId is required');
        }
        return value;
      })(),
      releaseVersion: (() {
        final value = json['releaseVersion']?.toString();
        if (value == null) {
          throw FormatException('ChannelRolloutResponse.releaseVersion is required');
        }
        return value;
      })(),
      strategy: (() {
        final value = json['strategy']?.toString();
        if (value == null) {
          throw FormatException('ChannelRolloutResponse.strategy is required');
        }
        return value;
      })(),
      percentage: json['percentage'] is int ? json['percentage'] : null,
      rolloutStatus: (() {
        final value = json['rolloutStatus']?.toString();
        if (value == null) {
          throw FormatException('ChannelRolloutResponse.rolloutStatus is required');
        }
        return value;
      })(),
      supersedesRolloutId: json['supersedesRolloutId']?.toString(),
      requestedAt: (() {
        final value = json['requestedAt']?.toString();
        if (value == null) {
          throw FormatException('ChannelRolloutResponse.requestedAt is required');
        }
        return value;
      })(),
      completedAt: json['completedAt']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'channelId': channelId,
      'releaseId': releaseId,
      'releaseVersion': releaseVersion,
      'strategy': strategy,
      'percentage': percentage,
      'rolloutStatus': rolloutStatus,
      'supersedesRolloutId': supersedesRolloutId,
      'requestedAt': requestedAt,
      'completedAt': completedAt,
    };
  }
}

class CreateAppDeploymentRequest {
  final String platformTargetId;
  final String releaseId;
  final String deploymentKind;
  final String deploymentTarget;
  final String? environment;
  final String? strategy;
  final int? percentage;
  final String idempotencyKey;

  CreateAppDeploymentRequest({
    required this.platformTargetId,
    required this.releaseId,
    required this.deploymentKind,
    required this.deploymentTarget,
    this.environment,
    this.strategy,
    this.percentage,
    required this.idempotencyKey
  });

  factory CreateAppDeploymentRequest.fromJson(Map<String, dynamic> json) {
    return CreateAppDeploymentRequest(
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDeploymentRequest.platformTargetId is required');
        }
        return value;
      })(),
      releaseId: (() {
        final value = json['releaseId']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDeploymentRequest.releaseId is required');
        }
        return value;
      })(),
      deploymentKind: (() {
        final value = json['deploymentKind']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDeploymentRequest.deploymentKind is required');
        }
        return value;
      })(),
      deploymentTarget: (() {
        final value = json['deploymentTarget']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDeploymentRequest.deploymentTarget is required');
        }
        return value;
      })(),
      environment: json['environment']?.toString(),
      strategy: json['strategy']?.toString(),
      percentage: json['percentage'] is int ? json['percentage'] : null,
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDeploymentRequest.idempotencyKey is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'platformTargetId': platformTargetId,
      'releaseId': releaseId,
      'deploymentKind': deploymentKind,
      'deploymentTarget': deploymentTarget,
      'environment': environment,
      'strategy': strategy,
      'percentage': percentage,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class AppDeploymentResponse {
  final String id;
  final String appId;
  final String? platformTargetId;
  final String? siteId;
  final String? releaseId;
  final String? deploymentKind;
  final String? deploymentTarget;
  final String environment;
  final String? strategy;
  final int? percentage;
  final String? platformReviewRef;
  final String deploymentStatus;
  final String? rollbackFromDeploymentId;
  final String? startedAt;
  final String? completedAt;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppDeploymentResponse({
    required this.id,
    required this.appId,
    this.platformTargetId,
    this.siteId,
    this.releaseId,
    this.deploymentKind,
    this.deploymentTarget,
    required this.environment,
    this.strategy,
    this.percentage,
    this.platformReviewRef,
    required this.deploymentStatus,
    this.rollbackFromDeploymentId,
    this.startedAt,
    this.completedAt,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppDeploymentResponse.fromJson(Map<String, dynamic> json) {
    return AppDeploymentResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppDeploymentResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppDeploymentResponse.appId is required');
        }
        return value;
      })(),
      platformTargetId: json['platformTargetId']?.toString(),
      siteId: json['siteId']?.toString(),
      releaseId: json['releaseId']?.toString(),
      deploymentKind: json['deploymentKind']?.toString(),
      deploymentTarget: json['deploymentTarget']?.toString(),
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('AppDeploymentResponse.environment is required');
        }
        return value;
      })(),
      strategy: json['strategy']?.toString(),
      percentage: json['percentage'] is int ? json['percentage'] : null,
      platformReviewRef: json['platformReviewRef']?.toString(),
      deploymentStatus: (() {
        final value = json['deploymentStatus']?.toString();
        if (value == null) {
          throw FormatException('AppDeploymentResponse.deploymentStatus is required');
        }
        return value;
      })(),
      rollbackFromDeploymentId: json['rollbackFromDeploymentId']?.toString(),
      startedAt: json['startedAt']?.toString(),
      completedAt: json['completedAt']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppDeploymentResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppDeploymentResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppDeploymentResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'platformTargetId': platformTargetId,
      'siteId': siteId,
      'releaseId': releaseId,
      'deploymentKind': deploymentKind,
      'deploymentTarget': deploymentTarget,
      'environment': environment,
      'strategy': strategy,
      'percentage': percentage,
      'platformReviewRef': platformReviewRef,
      'deploymentStatus': deploymentStatus,
      'rollbackFromDeploymentId': rollbackFromDeploymentId,
      'startedAt': startedAt,
      'completedAt': completedAt,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class VmDeploymentDispatchRequest {
  final String subjectId;
  final String? projectId;
  final String taskId;
  final String operationId;
  final String idempotencyKey;
  final String fencingGeneration;
  final String deadlineUnixMs;
  final String runtimeProfile;

  VmDeploymentDispatchRequest({
    required this.subjectId,
    this.projectId,
    required this.taskId,
    required this.operationId,
    required this.idempotencyKey,
    required this.fencingGeneration,
    required this.deadlineUnixMs,
    required this.runtimeProfile
  });

  factory VmDeploymentDispatchRequest.fromJson(Map<String, dynamic> json) {
    return VmDeploymentDispatchRequest(
      subjectId: (() {
        final value = json['subjectId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchRequest.subjectId is required');
        }
        return value;
      })(),
      projectId: json['projectId']?.toString(),
      taskId: (() {
        final value = json['taskId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchRequest.taskId is required');
        }
        return value;
      })(),
      operationId: (() {
        final value = json['operationId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchRequest.operationId is required');
        }
        return value;
      })(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchRequest.idempotencyKey is required');
        }
        return value;
      })(),
      fencingGeneration: (() {
        final value = json['fencingGeneration']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchRequest.fencingGeneration is required');
        }
        return value;
      })(),
      deadlineUnixMs: (() {
        final value = json['deadlineUnixMs']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchRequest.deadlineUnixMs is required');
        }
        return value;
      })(),
      runtimeProfile: (() {
        final value = json['runtimeProfile']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchRequest.runtimeProfile is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'subjectId': subjectId,
      'projectId': projectId,
      'taskId': taskId,
      'operationId': operationId,
      'idempotencyKey': idempotencyKey,
      'fencingGeneration': fencingGeneration,
      'deadlineUnixMs': deadlineUnixMs,
      'runtimeProfile': runtimeProfile,
    };
  }
}

class VmDeploymentArtifactTarget {
  final String appId;
  final String platformTargetId;
  final String deploymentId;
  final String releaseId;
  final String packageId;
  final String packageFormat;
  final String runtimeProfile;
  final String driveNodeId;
  final String driveNodeVersionId;
  final String? driveSpaceId;
  final String digestSha256;
  final String manifestSha256;
  final String? runtimeReference;
  final String contentLengthBytes;

  VmDeploymentArtifactTarget({
    required this.appId,
    required this.platformTargetId,
    required this.deploymentId,
    required this.releaseId,
    required this.packageId,
    required this.packageFormat,
    required this.runtimeProfile,
    required this.driveNodeId,
    required this.driveNodeVersionId,
    this.driveSpaceId,
    required this.digestSha256,
    required this.manifestSha256,
    this.runtimeReference,
    required this.contentLengthBytes
  });

  factory VmDeploymentArtifactTarget.fromJson(Map<String, dynamic> json) {
    return VmDeploymentArtifactTarget(
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.appId is required');
        }
        return value;
      })(),
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.platformTargetId is required');
        }
        return value;
      })(),
      deploymentId: (() {
        final value = json['deploymentId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.deploymentId is required');
        }
        return value;
      })(),
      releaseId: (() {
        final value = json['releaseId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.releaseId is required');
        }
        return value;
      })(),
      packageId: (() {
        final value = json['packageId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.packageId is required');
        }
        return value;
      })(),
      packageFormat: (() {
        final value = json['packageFormat']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.packageFormat is required');
        }
        return value;
      })(),
      runtimeProfile: (() {
        final value = json['runtimeProfile']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.runtimeProfile is required');
        }
        return value;
      })(),
      driveNodeId: (() {
        final value = json['driveNodeId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.driveNodeId is required');
        }
        return value;
      })(),
      driveNodeVersionId: (() {
        final value = json['driveNodeVersionId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.driveNodeVersionId is required');
        }
        return value;
      })(),
      driveSpaceId: json['driveSpaceId']?.toString(),
      digestSha256: (() {
        final value = json['digestSha256']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.digestSha256 is required');
        }
        return value;
      })(),
      manifestSha256: (() {
        final value = json['manifestSha256']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.manifestSha256 is required');
        }
        return value;
      })(),
      runtimeReference: json['runtimeReference']?.toString(),
      contentLengthBytes: (() {
        final value = json['contentLengthBytes']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentArtifactTarget.contentLengthBytes is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'appId': appId,
      'platformTargetId': platformTargetId,
      'deploymentId': deploymentId,
      'releaseId': releaseId,
      'packageId': packageId,
      'packageFormat': packageFormat,
      'runtimeProfile': runtimeProfile,
      'driveNodeId': driveNodeId,
      'driveNodeVersionId': driveNodeVersionId,
      'driveSpaceId': driveSpaceId,
      'digestSha256': digestSha256,
      'manifestSha256': manifestSha256,
      'runtimeReference': runtimeReference,
      'contentLengthBytes': contentLengthBytes,
    };
  }
}

class VmArtifactReadDelegation {
  final String issuer;
  final String tenantId;
  final String subjectId;
  final String? projectId;
  final String appId;
  final String platformTargetId;
  final String deploymentId;
  final String releaseId;
  final String packageId;
  final String driveNodeId;
  final String driveNodeVersionId;
  final String format;
  final String? runtimeReference;
  final String digestSha256;
  final String? manifestSha256;
  final String operationId;
  final String audience;
  final String issuedAtUnixMs;
  final String expiresAtUnixMs;
  final String replayId;
  final String contentLengthBytes;
  final String signedToken;

  VmArtifactReadDelegation({
    required this.issuer,
    required this.tenantId,
    required this.subjectId,
    this.projectId,
    required this.appId,
    required this.platformTargetId,
    required this.deploymentId,
    required this.releaseId,
    required this.packageId,
    required this.driveNodeId,
    required this.driveNodeVersionId,
    required this.format,
    this.runtimeReference,
    required this.digestSha256,
    this.manifestSha256,
    required this.operationId,
    required this.audience,
    required this.issuedAtUnixMs,
    required this.expiresAtUnixMs,
    required this.replayId,
    required this.contentLengthBytes,
    required this.signedToken
  });

  factory VmArtifactReadDelegation.fromJson(Map<String, dynamic> json) {
    return VmArtifactReadDelegation(
      issuer: (() {
        final value = json['issuer']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.issuer is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.tenantId is required');
        }
        return value;
      })(),
      subjectId: (() {
        final value = json['subjectId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.subjectId is required');
        }
        return value;
      })(),
      projectId: json['projectId']?.toString(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.appId is required');
        }
        return value;
      })(),
      platformTargetId: (() {
        final value = json['platformTargetId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.platformTargetId is required');
        }
        return value;
      })(),
      deploymentId: (() {
        final value = json['deploymentId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.deploymentId is required');
        }
        return value;
      })(),
      releaseId: (() {
        final value = json['releaseId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.releaseId is required');
        }
        return value;
      })(),
      packageId: (() {
        final value = json['packageId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.packageId is required');
        }
        return value;
      })(),
      driveNodeId: (() {
        final value = json['driveNodeId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.driveNodeId is required');
        }
        return value;
      })(),
      driveNodeVersionId: (() {
        final value = json['driveNodeVersionId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.driveNodeVersionId is required');
        }
        return value;
      })(),
      format: (() {
        final value = json['format']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.format is required');
        }
        return value;
      })(),
      runtimeReference: json['runtimeReference']?.toString(),
      digestSha256: (() {
        final value = json['digestSha256']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.digestSha256 is required');
        }
        return value;
      })(),
      manifestSha256: json['manifestSha256']?.toString(),
      operationId: (() {
        final value = json['operationId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.operationId is required');
        }
        return value;
      })(),
      audience: (() {
        final value = json['audience']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.audience is required');
        }
        return value;
      })(),
      issuedAtUnixMs: (() {
        final value = json['issuedAtUnixMs']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.issuedAtUnixMs is required');
        }
        return value;
      })(),
      expiresAtUnixMs: (() {
        final value = json['expiresAtUnixMs']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.expiresAtUnixMs is required');
        }
        return value;
      })(),
      replayId: (() {
        final value = json['replayId']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.replayId is required');
        }
        return value;
      })(),
      contentLengthBytes: (() {
        final value = json['contentLengthBytes']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.contentLengthBytes is required');
        }
        return value;
      })(),
      signedToken: (() {
        final value = json['signedToken']?.toString();
        if (value == null) {
          throw FormatException('VmArtifactReadDelegation.signedToken is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'issuer': issuer,
      'tenantId': tenantId,
      'subjectId': subjectId,
      'projectId': projectId,
      'appId': appId,
      'platformTargetId': platformTargetId,
      'deploymentId': deploymentId,
      'releaseId': releaseId,
      'packageId': packageId,
      'driveNodeId': driveNodeId,
      'driveNodeVersionId': driveNodeVersionId,
      'format': format,
      'runtimeReference': runtimeReference,
      'digestSha256': digestSha256,
      'manifestSha256': manifestSha256,
      'operationId': operationId,
      'audience': audience,
      'issuedAtUnixMs': issuedAtUnixMs,
      'expiresAtUnixMs': expiresAtUnixMs,
      'replayId': replayId,
      'contentLengthBytes': contentLengthBytes,
      'signedToken': signedToken,
    };
  }
}

class VmDeploymentDispatchResponse {
  final bool accepted;
  final String tenantId;
  final String subjectId;
  final String? projectId;
  final String taskId;
  final String operationId;
  final String idempotencyKey;
  final String fencingGeneration;
  final String deadlineUnixMs;
  final VmDeploymentArtifactTarget target;
  final VmArtifactReadDelegation artifactDelegation;

  VmDeploymentDispatchResponse({
    required this.accepted,
    required this.tenantId,
    required this.subjectId,
    this.projectId,
    required this.taskId,
    required this.operationId,
    required this.idempotencyKey,
    required this.fencingGeneration,
    required this.deadlineUnixMs,
    required this.target,
    required this.artifactDelegation
  });

  factory VmDeploymentDispatchResponse.fromJson(Map<String, dynamic> json) {
    return VmDeploymentDispatchResponse(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('VmDeploymentDispatchResponse.accepted is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchResponse.tenantId is required');
        }
        return value;
      })(),
      subjectId: (() {
        final value = json['subjectId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchResponse.subjectId is required');
        }
        return value;
      })(),
      projectId: json['projectId']?.toString(),
      taskId: (() {
        final value = json['taskId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchResponse.taskId is required');
        }
        return value;
      })(),
      operationId: (() {
        final value = json['operationId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchResponse.operationId is required');
        }
        return value;
      })(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchResponse.idempotencyKey is required');
        }
        return value;
      })(),
      fencingGeneration: (() {
        final value = json['fencingGeneration']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchResponse.fencingGeneration is required');
        }
        return value;
      })(),
      deadlineUnixMs: (() {
        final value = json['deadlineUnixMs']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentDispatchResponse.deadlineUnixMs is required');
        }
        return value;
      })(),
      target: (() {
        final map = _sdkworkAsMap(json['target']);
        if (map == null) {
          throw FormatException('VmDeploymentDispatchResponse.target is required');
        }
        return VmDeploymentArtifactTarget.fromJson(map);
      })(),
      artifactDelegation: (() {
        final map = _sdkworkAsMap(json['artifactDelegation']);
        if (map == null) {
          throw FormatException('VmDeploymentDispatchResponse.artifactDelegation is required');
        }
        return VmArtifactReadDelegation.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'tenantId': tenantId,
      'subjectId': subjectId,
      'projectId': projectId,
      'taskId': taskId,
      'operationId': operationId,
      'idempotencyKey': idempotencyKey,
      'fencingGeneration': fencingGeneration,
      'deadlineUnixMs': deadlineUnixMs,
      'target': target.toJson(),
      'artifactDelegation': artifactDelegation.toJson(),
    };
  }
}

class VmDeploymentObservationRequest {
  final String subjectId;
  final String? projectId;
  final String taskId;
  final String operationId;
  final String idempotencyKey;
  final String fencingGeneration;
  final String sequence;
  final String observationIdempotencyKey;
  final String status;
  final String executionRef;
  final String resultDigestSha256;
  final String observedAt;

  VmDeploymentObservationRequest({
    required this.subjectId,
    this.projectId,
    required this.taskId,
    required this.operationId,
    required this.idempotencyKey,
    required this.fencingGeneration,
    required this.sequence,
    required this.observationIdempotencyKey,
    required this.status,
    required this.executionRef,
    required this.resultDigestSha256,
    required this.observedAt
  });

  factory VmDeploymentObservationRequest.fromJson(Map<String, dynamic> json) {
    return VmDeploymentObservationRequest(
      subjectId: (() {
        final value = json['subjectId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.subjectId is required');
        }
        return value;
      })(),
      projectId: json['projectId']?.toString(),
      taskId: (() {
        final value = json['taskId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.taskId is required');
        }
        return value;
      })(),
      operationId: (() {
        final value = json['operationId']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.operationId is required');
        }
        return value;
      })(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.idempotencyKey is required');
        }
        return value;
      })(),
      fencingGeneration: (() {
        final value = json['fencingGeneration']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.fencingGeneration is required');
        }
        return value;
      })(),
      sequence: (() {
        final value = json['sequence']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.sequence is required');
        }
        return value;
      })(),
      observationIdempotencyKey: (() {
        final value = json['observationIdempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.observationIdempotencyKey is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.status is required');
        }
        return value;
      })(),
      executionRef: (() {
        final value = json['executionRef']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.executionRef is required');
        }
        return value;
      })(),
      resultDigestSha256: (() {
        final value = json['resultDigestSha256']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.resultDigestSha256 is required');
        }
        return value;
      })(),
      observedAt: (() {
        final value = json['observedAt']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationRequest.observedAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'subjectId': subjectId,
      'projectId': projectId,
      'taskId': taskId,
      'operationId': operationId,
      'idempotencyKey': idempotencyKey,
      'fencingGeneration': fencingGeneration,
      'sequence': sequence,
      'observationIdempotencyKey': observationIdempotencyKey,
      'status': status,
      'executionRef': executionRef,
      'resultDigestSha256': resultDigestSha256,
      'observedAt': observedAt,
    };
  }
}

class VmDeploymentObservationResponse {
  final bool accepted;
  final AppDeploymentResponse deployment;
  final String sequence;
  final String executionRef;
  final String resultDigestSha256;
  final String observedAt;

  VmDeploymentObservationResponse({
    required this.accepted,
    required this.deployment,
    required this.sequence,
    required this.executionRef,
    required this.resultDigestSha256,
    required this.observedAt
  });

  factory VmDeploymentObservationResponse.fromJson(Map<String, dynamic> json) {
    return VmDeploymentObservationResponse(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('VmDeploymentObservationResponse.accepted is required');
        }
        return value;
      })(),
      deployment: (() {
        final map = _sdkworkAsMap(json['deployment']);
        if (map == null) {
          throw FormatException('VmDeploymentObservationResponse.deployment is required');
        }
        return AppDeploymentResponse.fromJson(map);
      })(),
      sequence: (() {
        final value = json['sequence']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationResponse.sequence is required');
        }
        return value;
      })(),
      executionRef: (() {
        final value = json['executionRef']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationResponse.executionRef is required');
        }
        return value;
      })(),
      resultDigestSha256: (() {
        final value = json['resultDigestSha256']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationResponse.resultDigestSha256 is required');
        }
        return value;
      })(),
      observedAt: (() {
        final value = json['observedAt']?.toString();
        if (value == null) {
          throw FormatException('VmDeploymentObservationResponse.observedAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'deployment': deployment.toJson(),
      'sequence': sequence,
      'executionRef': executionRef,
      'resultDigestSha256': resultDigestSha256,
      'observedAt': observedAt,
    };
  }
}

class CreateSigningIdentityRequest {
  final String identityName;
  final String signingKind;
  final String? platformTargetId;
  final String? fingerprintSha256;
  final String? expiresAt;
  final String? secretRef;
  final String? idempotencyKey;

  CreateSigningIdentityRequest({
    required this.identityName,
    required this.signingKind,
    this.platformTargetId,
    this.fingerprintSha256,
    this.expiresAt,
    this.secretRef,
    this.idempotencyKey
  });

  factory CreateSigningIdentityRequest.fromJson(Map<String, dynamic> json) {
    return CreateSigningIdentityRequest(
      identityName: (() {
        final value = json['identityName']?.toString();
        if (value == null) {
          throw FormatException('CreateSigningIdentityRequest.identityName is required');
        }
        return value;
      })(),
      signingKind: (() {
        final value = json['signingKind']?.toString();
        if (value == null) {
          throw FormatException('CreateSigningIdentityRequest.signingKind is required');
        }
        return value;
      })(),
      platformTargetId: json['platformTargetId']?.toString(),
      fingerprintSha256: json['fingerprintSha256']?.toString(),
      expiresAt: json['expiresAt']?.toString(),
      secretRef: json['secretRef']?.toString(),
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'identityName': identityName,
      'signingKind': signingKind,
      'platformTargetId': platformTargetId,
      'fingerprintSha256': fingerprintSha256,
      'expiresAt': expiresAt,
      'secretRef': secretRef,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class SigningIdentityResponse {
  final String id;
  final String identityName;
  final String signingKind;
  final String? platformTargetId;
  final String? fingerprintSha256;
  final String? expiresAt;
  final String? secretRef;
  final String identityStatus;
  final String createdAt;
  final String updatedAt;
  final String version;

  SigningIdentityResponse({
    required this.id,
    required this.identityName,
    required this.signingKind,
    this.platformTargetId,
    this.fingerprintSha256,
    this.expiresAt,
    this.secretRef,
    required this.identityStatus,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory SigningIdentityResponse.fromJson(Map<String, dynamic> json) {
    return SigningIdentityResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentityResponse.id is required');
        }
        return value;
      })(),
      identityName: (() {
        final value = json['identityName']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentityResponse.identityName is required');
        }
        return value;
      })(),
      signingKind: (() {
        final value = json['signingKind']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentityResponse.signingKind is required');
        }
        return value;
      })(),
      platformTargetId: json['platformTargetId']?.toString(),
      fingerprintSha256: json['fingerprintSha256']?.toString(),
      expiresAt: json['expiresAt']?.toString(),
      secretRef: json['secretRef']?.toString(),
      identityStatus: (() {
        final value = json['identityStatus']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentityResponse.identityStatus is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentityResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentityResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentityResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'identityName': identityName,
      'signingKind': signingKind,
      'platformTargetId': platformTargetId,
      'fingerprintSha256': fingerprintSha256,
      'expiresAt': expiresAt,
      'secretRef': secretRef,
      'identityStatus': identityStatus,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class UsageEventResponse {
  final String id;
  final String tenantId;
  final String? siteId;
  final String periodStart;
  final String dimension;
  final String quantity;
  final String unit;
  final String? sourceTargetUuid;
  final String? sourceWindowId;
  final String deduplicationKey;
  final String observedAt;
  final String createdAt;

  UsageEventResponse({
    required this.id,
    required this.tenantId,
    this.siteId,
    required this.periodStart,
    required this.dimension,
    required this.quantity,
    required this.unit,
    this.sourceTargetUuid,
    this.sourceWindowId,
    required this.deduplicationKey,
    required this.observedAt,
    required this.createdAt
  });

  factory UsageEventResponse.fromJson(Map<String, dynamic> json) {
    return UsageEventResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.id is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.tenantId is required');
        }
        return value;
      })(),
      siteId: json['siteId']?.toString(),
      periodStart: (() {
        final value = json['periodStart']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.periodStart is required');
        }
        return value;
      })(),
      dimension: (() {
        final value = json['dimension']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.dimension is required');
        }
        return value;
      })(),
      quantity: (() {
        final value = json['quantity']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.quantity is required');
        }
        return value;
      })(),
      unit: (() {
        final value = json['unit']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.unit is required');
        }
        return value;
      })(),
      sourceTargetUuid: json['sourceTargetUuid']?.toString(),
      sourceWindowId: json['sourceWindowId']?.toString(),
      deduplicationKey: (() {
        final value = json['deduplicationKey']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.deduplicationKey is required');
        }
        return value;
      })(),
      observedAt: (() {
        final value = json['observedAt']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.observedAt is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('UsageEventResponse.createdAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'tenantId': tenantId,
      'siteId': siteId,
      'periodStart': periodStart,
      'dimension': dimension,
      'quantity': quantity,
      'unit': unit,
      'sourceTargetUuid': sourceTargetUuid,
      'sourceWindowId': sourceWindowId,
      'deduplicationKey': deduplicationKey,
      'observedAt': observedAt,
      'createdAt': createdAt,
    };
  }
}

class CdnDomainResponse {
  final String id;
  final String tenantId;
  final String appId;
  final String? bindingId;
  final String hostname;
  final String cdnProvider;
  final String providerAccountId;
  final String? providerDomainRef;
  final String? cnameTarget;
  final String environment;
  final String status;
  final String? verifiedAt;
  final String? lastSyncAt;
  final String createdAt;
  final String updatedAt;
  final String version;

  CdnDomainResponse({
    required this.id,
    required this.tenantId,
    required this.appId,
    this.bindingId,
    required this.hostname,
    required this.cdnProvider,
    required this.providerAccountId,
    this.providerDomainRef,
    this.cnameTarget,
    required this.environment,
    required this.status,
    this.verifiedAt,
    this.lastSyncAt,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory CdnDomainResponse.fromJson(Map<String, dynamic> json) {
    return CdnDomainResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.id is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.tenantId is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.appId is required');
        }
        return value;
      })(),
      bindingId: json['bindingId']?.toString(),
      hostname: (() {
        final value = json['hostname']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.hostname is required');
        }
        return value;
      })(),
      cdnProvider: (() {
        final value = json['cdnProvider']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.cdnProvider is required');
        }
        return value;
      })(),
      providerAccountId: (() {
        final value = json['providerAccountId']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.providerAccountId is required');
        }
        return value;
      })(),
      providerDomainRef: json['providerDomainRef']?.toString(),
      cnameTarget: json['cnameTarget']?.toString(),
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.environment is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.status is required');
        }
        return value;
      })(),
      verifiedAt: json['verifiedAt']?.toString(),
      lastSyncAt: json['lastSyncAt']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'tenantId': tenantId,
      'appId': appId,
      'bindingId': bindingId,
      'hostname': hostname,
      'cdnProvider': cdnProvider,
      'providerAccountId': providerAccountId,
      'providerDomainRef': providerDomainRef,
      'cnameTarget': cnameTarget,
      'environment': environment,
      'status': status,
      'verifiedAt': verifiedAt,
      'lastSyncAt': lastSyncAt,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateCdnDomainRequest {
  final String hostname;
  final String cdnProvider;
  final String providerAccountId;
  final String? bindingId;
  final String? providerDomainRef;
  final String? cnameTarget;
  final String? environment;

  CreateCdnDomainRequest({
    required this.hostname,
    required this.cdnProvider,
    required this.providerAccountId,
    this.bindingId,
    this.providerDomainRef,
    this.cnameTarget,
    this.environment
  });

  factory CreateCdnDomainRequest.fromJson(Map<String, dynamic> json) {
    return CreateCdnDomainRequest(
      hostname: (() {
        final value = json['hostname']?.toString();
        if (value == null) {
          throw FormatException('CreateCdnDomainRequest.hostname is required');
        }
        return value;
      })(),
      cdnProvider: (() {
        final value = json['cdnProvider']?.toString();
        if (value == null) {
          throw FormatException('CreateCdnDomainRequest.cdnProvider is required');
        }
        return value;
      })(),
      providerAccountId: (() {
        final value = json['providerAccountId']?.toString();
        if (value == null) {
          throw FormatException('CreateCdnDomainRequest.providerAccountId is required');
        }
        return value;
      })(),
      bindingId: json['bindingId']?.toString(),
      providerDomainRef: json['providerDomainRef']?.toString(),
      cnameTarget: json['cnameTarget']?.toString(),
      environment: json['environment']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'hostname': hostname,
      'cdnProvider': cdnProvider,
      'providerAccountId': providerAccountId,
      'bindingId': bindingId,
      'providerDomainRef': providerDomainRef,
      'cnameTarget': cnameTarget,
      'environment': environment,
    };
  }
}

class UpdateCdnDomainRequest {
  final String? status;
  final String? providerDomainRef;
  final String? cnameTarget;

  UpdateCdnDomainRequest({
    this.status,
    this.providerDomainRef,
    this.cnameTarget
  });

  factory UpdateCdnDomainRequest.fromJson(Map<String, dynamic> json) {
    return UpdateCdnDomainRequest(
      status: json['status']?.toString(),
      providerDomainRef: json['providerDomainRef']?.toString(),
      cnameTarget: json['cnameTarget']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'status': status,
      'providerDomainRef': providerDomainRef,
      'cnameTarget': cnameTarget,
    };
  }
}

class AppStorageSnapshotResponse {
  final String id;
  final String appId;
  final String environment;
  final String snapshotDate;
  final String? driveSpaceId;
  final String? providerResourceUuid;
  final String storageScope;
  final String usedBytes;
  final String objectCount;
  final String fileCount;
  final String source;
  final String? sourceRevision;
  final String capturedAt;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppStorageSnapshotResponse({
    required this.id,
    required this.appId,
    required this.environment,
    required this.snapshotDate,
    this.driveSpaceId,
    this.providerResourceUuid,
    required this.storageScope,
    required this.usedBytes,
    required this.objectCount,
    required this.fileCount,
    required this.source,
    this.sourceRevision,
    required this.capturedAt,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppStorageSnapshotResponse.fromJson(Map<String, dynamic> json) {
    return AppStorageSnapshotResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.appId is required');
        }
        return value;
      })(),
      environment: (() {
        final value = json['environment']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.environment is required');
        }
        return value;
      })(),
      snapshotDate: (() {
        final value = json['snapshotDate']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.snapshotDate is required');
        }
        return value;
      })(),
      driveSpaceId: json['driveSpaceId']?.toString(),
      providerResourceUuid: json['providerResourceUuid']?.toString(),
      storageScope: (() {
        final value = json['storageScope']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.storageScope is required');
        }
        return value;
      })(),
      usedBytes: (() {
        final value = json['usedBytes']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.usedBytes is required');
        }
        return value;
      })(),
      objectCount: (() {
        final value = json['objectCount']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.objectCount is required');
        }
        return value;
      })(),
      fileCount: (() {
        final value = json['fileCount']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.fileCount is required');
        }
        return value;
      })(),
      source: (() {
        final value = json['source']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.source is required');
        }
        return value;
      })(),
      sourceRevision: json['sourceRevision']?.toString(),
      capturedAt: (() {
        final value = json['capturedAt']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.capturedAt is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppStorageSnapshotResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'environment': environment,
      'snapshotDate': snapshotDate,
      'driveSpaceId': driveSpaceId,
      'providerResourceUuid': providerResourceUuid,
      'storageScope': storageScope,
      'usedBytes': usedBytes,
      'objectCount': objectCount,
      'fileCount': fileCount,
      'source': source,
      'sourceRevision': sourceRevision,
      'capturedAt': capturedAt,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateAppDatabaseProfileRequest {
  final String profileKey;
  final String dbEngine;
  final String catalogName;
  final String? schemaVersion;
  final String? baselineVersion;
  final String? migrationStrategy;

  CreateAppDatabaseProfileRequest({
    required this.profileKey,
    required this.dbEngine,
    required this.catalogName,
    this.schemaVersion,
    this.baselineVersion,
    this.migrationStrategy
  });

  factory CreateAppDatabaseProfileRequest.fromJson(Map<String, dynamic> json) {
    return CreateAppDatabaseProfileRequest(
      profileKey: (() {
        final value = json['profileKey']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDatabaseProfileRequest.profileKey is required');
        }
        return value;
      })(),
      dbEngine: (() {
        final value = json['dbEngine']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDatabaseProfileRequest.dbEngine is required');
        }
        return value;
      })(),
      catalogName: (() {
        final value = json['catalogName']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDatabaseProfileRequest.catalogName is required');
        }
        return value;
      })(),
      schemaVersion: json['schemaVersion']?.toString(),
      baselineVersion: json['baselineVersion']?.toString(),
      migrationStrategy: json['migrationStrategy']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'profileKey': profileKey,
      'dbEngine': dbEngine,
      'catalogName': catalogName,
      'schemaVersion': schemaVersion,
      'baselineVersion': baselineVersion,
      'migrationStrategy': migrationStrategy,
    };
  }
}

class UpdateAppDatabaseProfileRequest {
  final String? schemaVersion;
  final String? baselineVersion;
  final String? migrationStrategy;
  final String? profileStatus;

  UpdateAppDatabaseProfileRequest({
    this.schemaVersion,
    this.baselineVersion,
    this.migrationStrategy,
    this.profileStatus
  });

  factory UpdateAppDatabaseProfileRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAppDatabaseProfileRequest(
      schemaVersion: json['schemaVersion']?.toString(),
      baselineVersion: json['baselineVersion']?.toString(),
      migrationStrategy: json['migrationStrategy']?.toString(),
      profileStatus: json['profileStatus']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'schemaVersion': schemaVersion,
      'baselineVersion': baselineVersion,
      'migrationStrategy': migrationStrategy,
      'profileStatus': profileStatus,
    };
  }
}

class AppDatabaseProfileResponse {
  final String id;
  final String appId;
  final String profileKey;
  final String dbEngine;
  final String catalogName;
  final String? schemaVersion;
  final String? baselineVersion;
  final String migrationStrategy;
  final String profileStatus;
  final String migrationCount;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppDatabaseProfileResponse({
    required this.id,
    required this.appId,
    required this.profileKey,
    required this.dbEngine,
    required this.catalogName,
    this.schemaVersion,
    this.baselineVersion,
    required this.migrationStrategy,
    required this.profileStatus,
    required this.migrationCount,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppDatabaseProfileResponse.fromJson(Map<String, dynamic> json) {
    return AppDatabaseProfileResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.appId is required');
        }
        return value;
      })(),
      profileKey: (() {
        final value = json['profileKey']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.profileKey is required');
        }
        return value;
      })(),
      dbEngine: (() {
        final value = json['dbEngine']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.dbEngine is required');
        }
        return value;
      })(),
      catalogName: (() {
        final value = json['catalogName']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.catalogName is required');
        }
        return value;
      })(),
      schemaVersion: json['schemaVersion']?.toString(),
      baselineVersion: json['baselineVersion']?.toString(),
      migrationStrategy: (() {
        final value = json['migrationStrategy']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.migrationStrategy is required');
        }
        return value;
      })(),
      profileStatus: (() {
        final value = json['profileStatus']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.profileStatus is required');
        }
        return value;
      })(),
      migrationCount: (() {
        final value = json['migrationCount']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.migrationCount is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfileResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'profileKey': profileKey,
      'dbEngine': dbEngine,
      'catalogName': catalogName,
      'schemaVersion': schemaVersion,
      'baselineVersion': baselineVersion,
      'migrationStrategy': migrationStrategy,
      'profileStatus': profileStatus,
      'migrationCount': migrationCount,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateAppDatabaseMigrationRequest {
  final String migrationVersion;
  final String migrationName;
  final String checksumSha256;
  final String? scriptRef;

  CreateAppDatabaseMigrationRequest({
    required this.migrationVersion,
    required this.migrationName,
    required this.checksumSha256,
    this.scriptRef
  });

  factory CreateAppDatabaseMigrationRequest.fromJson(Map<String, dynamic> json) {
    return CreateAppDatabaseMigrationRequest(
      migrationVersion: (() {
        final value = json['migrationVersion']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDatabaseMigrationRequest.migrationVersion is required');
        }
        return value;
      })(),
      migrationName: (() {
        final value = json['migrationName']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDatabaseMigrationRequest.migrationName is required');
        }
        return value;
      })(),
      checksumSha256: (() {
        final value = json['checksumSha256']?.toString();
        if (value == null) {
          throw FormatException('CreateAppDatabaseMigrationRequest.checksumSha256 is required');
        }
        return value;
      })(),
      scriptRef: json['scriptRef']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'migrationVersion': migrationVersion,
      'migrationName': migrationName,
      'checksumSha256': checksumSha256,
      'scriptRef': scriptRef,
    };
  }
}

class AppDatabaseMigrationResponse {
  final String id;
  final String profileId;
  final String migrationVersion;
  final String migrationName;
  final String checksumSha256;
  final String? scriptRef;
  final String migrationStatus;
  final String? appliedAt;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppDatabaseMigrationResponse({
    required this.id,
    required this.profileId,
    required this.migrationVersion,
    required this.migrationName,
    required this.checksumSha256,
    this.scriptRef,
    required this.migrationStatus,
    this.appliedAt,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppDatabaseMigrationResponse.fromJson(Map<String, dynamic> json) {
    return AppDatabaseMigrationResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.id is required');
        }
        return value;
      })(),
      profileId: (() {
        final value = json['profileId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.profileId is required');
        }
        return value;
      })(),
      migrationVersion: (() {
        final value = json['migrationVersion']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.migrationVersion is required');
        }
        return value;
      })(),
      migrationName: (() {
        final value = json['migrationName']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.migrationName is required');
        }
        return value;
      })(),
      checksumSha256: (() {
        final value = json['checksumSha256']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.checksumSha256 is required');
        }
        return value;
      })(),
      scriptRef: json['scriptRef']?.toString(),
      migrationStatus: (() {
        final value = json['migrationStatus']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.migrationStatus is required');
        }
        return value;
      })(),
      appliedAt: json['appliedAt']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'profileId': profileId,
      'migrationVersion': migrationVersion,
      'migrationName': migrationName,
      'checksumSha256': checksumSha256,
      'scriptRef': scriptRef,
      'migrationStatus': migrationStatus,
      'appliedAt': appliedAt,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class CreateAppEnvironmentRequest {
  final String envKey;
  final String envName;
  final String envLevel;
  final bool? approvalRequired;

  CreateAppEnvironmentRequest({
    required this.envKey,
    required this.envName,
    required this.envLevel,
    this.approvalRequired
  });

  factory CreateAppEnvironmentRequest.fromJson(Map<String, dynamic> json) {
    return CreateAppEnvironmentRequest(
      envKey: (() {
        final value = json['envKey']?.toString();
        if (value == null) {
          throw FormatException('CreateAppEnvironmentRequest.envKey is required');
        }
        return value;
      })(),
      envName: (() {
        final value = json['envName']?.toString();
        if (value == null) {
          throw FormatException('CreateAppEnvironmentRequest.envName is required');
        }
        return value;
      })(),
      envLevel: (() {
        final value = json['envLevel']?.toString();
        if (value == null) {
          throw FormatException('CreateAppEnvironmentRequest.envLevel is required');
        }
        return value;
      })(),
      approvalRequired: json['approvalRequired'] is bool ? json['approvalRequired'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'envKey': envKey,
      'envName': envName,
      'envLevel': envLevel,
      'approvalRequired': approvalRequired,
    };
  }
}

class UpdateAppEnvironmentRequest {
  final String? envName;
  final bool? approvalRequired;
  final String? envStatus;

  UpdateAppEnvironmentRequest({
    this.envName,
    this.approvalRequired,
    this.envStatus
  });

  factory UpdateAppEnvironmentRequest.fromJson(Map<String, dynamic> json) {
    return UpdateAppEnvironmentRequest(
      envName: json['envName']?.toString(),
      approvalRequired: json['approvalRequired'] is bool ? json['approvalRequired'] : null,
      envStatus: json['envStatus']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'envName': envName,
      'approvalRequired': approvalRequired,
      'envStatus': envStatus,
    };
  }
}

class AppEnvironmentResponse {
  final String id;
  final String appId;
  final String envKey;
  final String envName;
  final String envLevel;
  final bool approvalRequired;
  final String? currentReleaseId;
  final String? currentReleaseVersion;
  final String envStatus;
  final String createdAt;
  final String updatedAt;
  final String version;

  AppEnvironmentResponse({
    required this.id,
    required this.appId,
    required this.envKey,
    required this.envName,
    required this.envLevel,
    required this.approvalRequired,
    this.currentReleaseId,
    this.currentReleaseVersion,
    required this.envStatus,
    required this.createdAt,
    required this.updatedAt,
    required this.version
  });

  factory AppEnvironmentResponse.fromJson(Map<String, dynamic> json) {
    return AppEnvironmentResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.appId is required');
        }
        return value;
      })(),
      envKey: (() {
        final value = json['envKey']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.envKey is required');
        }
        return value;
      })(),
      envName: (() {
        final value = json['envName']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.envName is required');
        }
        return value;
      })(),
      envLevel: (() {
        final value = json['envLevel']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.envLevel is required');
        }
        return value;
      })(),
      approvalRequired: (() {
        final value = json['approvalRequired'];
        if (value is! bool) {
          throw FormatException('AppEnvironmentResponse.approvalRequired is required');
        }
        return value;
      })(),
      currentReleaseId: json['currentReleaseId']?.toString(),
      currentReleaseVersion: json['currentReleaseVersion']?.toString(),
      envStatus: (() {
        final value = json['envStatus']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.envStatus is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'envKey': envKey,
      'envName': envName,
      'envLevel': envLevel,
      'approvalRequired': approvalRequired,
      'currentReleaseId': currentReleaseId,
      'currentReleaseVersion': currentReleaseVersion,
      'envStatus': envStatus,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class PromoteEnvironmentRequest {
  final String releaseId;
  final String? fromEnvironmentId;
  final bool? approve;
  final String? approverUserId;
  final String? note;

  PromoteEnvironmentRequest({
    required this.releaseId,
    this.fromEnvironmentId,
    this.approve,
    this.approverUserId,
    this.note
  });

  factory PromoteEnvironmentRequest.fromJson(Map<String, dynamic> json) {
    return PromoteEnvironmentRequest(
      releaseId: (() {
        final value = json['releaseId']?.toString();
        if (value == null) {
          throw FormatException('PromoteEnvironmentRequest.releaseId is required');
        }
        return value;
      })(),
      fromEnvironmentId: json['fromEnvironmentId']?.toString(),
      approve: json['approve'] is bool ? json['approve'] : null,
      approverUserId: json['approverUserId']?.toString(),
      note: json['note']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'releaseId': releaseId,
      'fromEnvironmentId': fromEnvironmentId,
      'approve': approve,
      'approverUserId': approverUserId,
      'note': note,
    };
  }
}

class EnvironmentPromotionResponse {
  final String id;
  final String appId;
  final String environmentId;
  final String environmentKey;
  final String releaseId;
  final String releaseVersion;
  final String? fromEnvironmentId;
  final String? fromEnvironmentKey;
  final String? promotedBy;
  final String? approverUserId;
  final String? note;
  final String createdAt;

  EnvironmentPromotionResponse({
    required this.id,
    required this.appId,
    required this.environmentId,
    required this.environmentKey,
    required this.releaseId,
    required this.releaseVersion,
    this.fromEnvironmentId,
    this.fromEnvironmentKey,
    this.promotedBy,
    this.approverUserId,
    this.note,
    required this.createdAt
  });

  factory EnvironmentPromotionResponse.fromJson(Map<String, dynamic> json) {
    return EnvironmentPromotionResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('EnvironmentPromotionResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('EnvironmentPromotionResponse.appId is required');
        }
        return value;
      })(),
      environmentId: (() {
        final value = json['environmentId']?.toString();
        if (value == null) {
          throw FormatException('EnvironmentPromotionResponse.environmentId is required');
        }
        return value;
      })(),
      environmentKey: (() {
        final value = json['environmentKey']?.toString();
        if (value == null) {
          throw FormatException('EnvironmentPromotionResponse.environmentKey is required');
        }
        return value;
      })(),
      releaseId: (() {
        final value = json['releaseId']?.toString();
        if (value == null) {
          throw FormatException('EnvironmentPromotionResponse.releaseId is required');
        }
        return value;
      })(),
      releaseVersion: (() {
        final value = json['releaseVersion']?.toString();
        if (value == null) {
          throw FormatException('EnvironmentPromotionResponse.releaseVersion is required');
        }
        return value;
      })(),
      fromEnvironmentId: json['fromEnvironmentId']?.toString(),
      fromEnvironmentKey: json['fromEnvironmentKey']?.toString(),
      promotedBy: json['promotedBy']?.toString(),
      approverUserId: json['approverUserId']?.toString(),
      note: json['note']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('EnvironmentPromotionResponse.createdAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'environmentId': environmentId,
      'environmentKey': environmentKey,
      'releaseId': releaseId,
      'releaseVersion': releaseVersion,
      'fromEnvironmentId': fromEnvironmentId,
      'fromEnvironmentKey': fromEnvironmentKey,
      'promotedBy': promotedBy,
      'approverUserId': approverUserId,
      'note': note,
      'createdAt': createdAt,
    };
  }
}

class DownloadCatalogDocument {
  final String schemaVersion;
  final String generatedAt;
  final DownloadProductDocument product;
  final List<DownloadCardDocument> cards;

  DownloadCatalogDocument({
    required this.schemaVersion,
    required this.generatedAt,
    required this.product,
    required this.cards
  });

  factory DownloadCatalogDocument.fromJson(Map<String, dynamic> json) {
    return DownloadCatalogDocument(
      schemaVersion: (() {
        final value = json['schemaVersion']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogDocument.schemaVersion is required');
        }
        return value;
      })(),
      generatedAt: (() {
        final value = json['generatedAt']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogDocument.generatedAt is required');
        }
        return value;
      })(),
      product: (() {
        final map = _sdkworkAsMap(json['product']);
        if (map == null) {
          throw FormatException('DownloadCatalogDocument.product is required');
        }
        return DownloadProductDocument.fromJson(map);
      })(),
      cards: (() {
        final list = _sdkworkAsList(json['cards']);
        if (list == null) {
          throw FormatException('DownloadCatalogDocument.cards is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : DownloadCardDocument.fromJson(map);
      })())
            .whereType<DownloadCardDocument>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'schemaVersion': schemaVersion,
      'generatedAt': generatedAt,
      'product': product.toJson(),
      'cards': cards.map((item) => item.toJson()).toList(),
    };
  }
}

class DownloadProductDocument {
  final String id;
  final String name;
  final String version;
  final String? channel;

  DownloadProductDocument({
    required this.id,
    required this.name,
    required this.version,
    this.channel
  });

  factory DownloadProductDocument.fromJson(Map<String, dynamic> json) {
    return DownloadProductDocument(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DownloadProductDocument.id is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('DownloadProductDocument.name is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('DownloadProductDocument.version is required');
        }
        return value;
      })(),
      channel: json['channel']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'name': name,
      'version': version,
      'channel': channel,
    };
  }
}

class DownloadCardDocument {
  final String id;
  final String title;
  final String description;
  final String? icon;
  final String? tone;
  final String? kind;
  final String? badge;
  final String primaryActionStrategy;
  final List<DownloadActionDocument> actions;

  DownloadCardDocument({
    required this.id,
    required this.title,
    required this.description,
    this.icon,
    this.tone,
    this.kind,
    this.badge,
    required this.primaryActionStrategy,
    required this.actions
  });

  factory DownloadCardDocument.fromJson(Map<String, dynamic> json) {
    return DownloadCardDocument(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardDocument.id is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardDocument.title is required');
        }
        return value;
      })(),
      description: (() {
        final value = json['description']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardDocument.description is required');
        }
        return value;
      })(),
      icon: json['icon']?.toString(),
      tone: json['tone']?.toString(),
      kind: json['kind']?.toString(),
      badge: json['badge']?.toString(),
      primaryActionStrategy: (() {
        final value = json['primaryActionStrategy']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardDocument.primaryActionStrategy is required');
        }
        return value;
      })(),
      actions: (() {
        final list = _sdkworkAsList(json['actions']);
        if (list == null) {
          throw FormatException('DownloadCardDocument.actions is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : DownloadActionDocument.fromJson(map);
      })())
            .whereType<DownloadActionDocument>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'title': title,
      'description': description,
      'icon': icon,
      'tone': tone,
      'kind': kind,
      'badge': badge,
      'primaryActionStrategy': primaryActionStrategy,
      'actions': actions.map((item) => item.toJson()).toList(),
    };
  }
}

class DownloadActionDocument {
  final String id;
  final String label;
  final String platform;
  final String architecture;
  final String href;
  final String? fileName;
  final String? version;
  final String? releaseTag;
  final String? sizeBytes;
  final String? sha256;
  final bool primary;
  final bool disabled;
  final String? unavailableLabel;

  DownloadActionDocument({
    required this.id,
    required this.label,
    required this.platform,
    required this.architecture,
    required this.href,
    this.fileName,
    this.version,
    this.releaseTag,
    this.sizeBytes,
    this.sha256,
    required this.primary,
    required this.disabled,
    this.unavailableLabel
  });

  factory DownloadActionDocument.fromJson(Map<String, dynamic> json) {
    return DownloadActionDocument(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DownloadActionDocument.id is required');
        }
        return value;
      })(),
      label: (() {
        final value = json['label']?.toString();
        if (value == null) {
          throw FormatException('DownloadActionDocument.label is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('DownloadActionDocument.platform is required');
        }
        return value;
      })(),
      architecture: (() {
        final value = json['architecture']?.toString();
        if (value == null) {
          throw FormatException('DownloadActionDocument.architecture is required');
        }
        return value;
      })(),
      href: (() {
        final value = json['href']?.toString();
        if (value == null) {
          throw FormatException('DownloadActionDocument.href is required');
        }
        return value;
      })(),
      fileName: json['fileName']?.toString(),
      version: json['version']?.toString(),
      releaseTag: json['releaseTag']?.toString(),
      sizeBytes: json['sizeBytes']?.toString(),
      sha256: json['sha256']?.toString(),
      primary: (() {
        final value = json['primary'];
        if (value is! bool) {
          throw FormatException('DownloadActionDocument.primary is required');
        }
        return value;
      })(),
      disabled: (() {
        final value = json['disabled'];
        if (value is! bool) {
          throw FormatException('DownloadActionDocument.disabled is required');
        }
        return value;
      })(),
      unavailableLabel: json['unavailableLabel']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'label': label,
      'platform': platform,
      'architecture': architecture,
      'href': href,
      'fileName': fileName,
      'version': version,
      'releaseTag': releaseTag,
      'sizeBytes': sizeBytes,
      'sha256': sha256,
      'primary': primary,
      'disabled': disabled,
      'unavailableLabel': unavailableLabel,
    };
  }
}

class DownloadConfigDocument {
  final int schemaVersion;
  final DownloadConfigReleaseDocument release;
  final List<DownloadConfigArtifactDocument> artifacts;

  DownloadConfigDocument({
    required this.schemaVersion,
    required this.release,
    required this.artifacts
  });

  factory DownloadConfigDocument.fromJson(Map<String, dynamic> json) {
    return DownloadConfigDocument(
      schemaVersion: (() {
        final value = json['schemaVersion'];
        if (value is! int) {
          throw FormatException('DownloadConfigDocument.schemaVersion is required');
        }
        return value;
      })(),
      release: (() {
        final map = _sdkworkAsMap(json['release']);
        if (map == null) {
          throw FormatException('DownloadConfigDocument.release is required');
        }
        return DownloadConfigReleaseDocument.fromJson(map);
      })(),
      artifacts: (() {
        final list = _sdkworkAsList(json['artifacts']);
        if (list == null) {
          throw FormatException('DownloadConfigDocument.artifacts is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : DownloadConfigArtifactDocument.fromJson(map);
      })())
            .whereType<DownloadConfigArtifactDocument>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'schemaVersion': schemaVersion,
      'release': release.toJson(),
      'artifacts': artifacts.map((item) => item.toJson()).toList(),
    };
  }
}

class DownloadConfigReleaseDocument {
  final String version;
  final String channel;
  final String releasedAt;
  final String downloadBaseUrl;

  DownloadConfigReleaseDocument({
    required this.version,
    required this.channel,
    required this.releasedAt,
    required this.downloadBaseUrl
  });

  factory DownloadConfigReleaseDocument.fromJson(Map<String, dynamic> json) {
    return DownloadConfigReleaseDocument(
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigReleaseDocument.version is required');
        }
        return value;
      })(),
      channel: (() {
        final value = json['channel']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigReleaseDocument.channel is required');
        }
        return value;
      })(),
      releasedAt: (() {
        final value = json['releasedAt']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigReleaseDocument.releasedAt is required');
        }
        return value;
      })(),
      downloadBaseUrl: (() {
        final value = json['downloadBaseUrl']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigReleaseDocument.downloadBaseUrl is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'version': version,
      'channel': channel,
      'releasedAt': releasedAt,
      'downloadBaseUrl': downloadBaseUrl,
    };
  }
}

class DownloadConfigArtifactDocument {
  final String id;
  final String os;
  final String arch;
  final String format;
  final String pkgName;
  final String sha256;
  final String? url;
  final String deliveryType;
  final String? deviceForm;
  final String? installChannel;
  final String? qrUrl;
  final String? notes;

  DownloadConfigArtifactDocument({
    required this.id,
    required this.os,
    required this.arch,
    required this.format,
    required this.pkgName,
    required this.sha256,
    this.url,
    required this.deliveryType,
    this.deviceForm,
    this.installChannel,
    this.qrUrl,
    this.notes
  });

  factory DownloadConfigArtifactDocument.fromJson(Map<String, dynamic> json) {
    return DownloadConfigArtifactDocument(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigArtifactDocument.id is required');
        }
        return value;
      })(),
      os: (() {
        final value = json['os']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigArtifactDocument.os is required');
        }
        return value;
      })(),
      arch: (() {
        final value = json['arch']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigArtifactDocument.arch is required');
        }
        return value;
      })(),
      format: (() {
        final value = json['format']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigArtifactDocument.format is required');
        }
        return value;
      })(),
      pkgName: (() {
        final value = json['pkgName']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigArtifactDocument.pkgName is required');
        }
        return value;
      })(),
      sha256: (() {
        final value = json['sha256']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigArtifactDocument.sha256 is required');
        }
        return value;
      })(),
      url: json['url']?.toString(),
      deliveryType: (() {
        final value = json['deliveryType']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigArtifactDocument.deliveryType is required');
        }
        return value;
      })(),
      deviceForm: json['deviceForm']?.toString(),
      installChannel: json['installChannel']?.toString(),
      qrUrl: json['qrUrl']?.toString(),
      notes: json['notes']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'os': os,
      'arch': arch,
      'format': format,
      'pkgName': pkgName,
      'sha256': sha256,
      'url': url,
      'deliveryType': deliveryType,
      'deviceForm': deviceForm,
      'installChannel': installChannel,
      'qrUrl': qrUrl,
      'notes': notes,
    };
  }
}

class DownloadUpdateConfigDocument {
  final String schemaVersion;
  final String catalogKey;
  final String itemKey;
  final String productKey;
  final String platform;
  final String architecture;
  final String? version;
  final String revision;
  final DownloadUpdateSettingsDocument update;

  DownloadUpdateConfigDocument({
    required this.schemaVersion,
    required this.catalogKey,
    required this.itemKey,
    required this.productKey,
    required this.platform,
    required this.architecture,
    this.version,
    required this.revision,
    required this.update
  });

  factory DownloadUpdateConfigDocument.fromJson(Map<String, dynamic> json) {
    return DownloadUpdateConfigDocument(
      schemaVersion: (() {
        final value = json['schemaVersion']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateConfigDocument.schemaVersion is required');
        }
        return value;
      })(),
      catalogKey: (() {
        final value = json['catalogKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateConfigDocument.catalogKey is required');
        }
        return value;
      })(),
      itemKey: (() {
        final value = json['itemKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateConfigDocument.itemKey is required');
        }
        return value;
      })(),
      productKey: (() {
        final value = json['productKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateConfigDocument.productKey is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateConfigDocument.platform is required');
        }
        return value;
      })(),
      architecture: (() {
        final value = json['architecture']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateConfigDocument.architecture is required');
        }
        return value;
      })(),
      version: json['version']?.toString(),
      revision: (() {
        final value = json['revision']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateConfigDocument.revision is required');
        }
        return value;
      })(),
      update: (() {
        final map = _sdkworkAsMap(json['update']);
        if (map == null) {
          throw FormatException('DownloadUpdateConfigDocument.update is required');
        }
        return DownloadUpdateSettingsDocument.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'schemaVersion': schemaVersion,
      'catalogKey': catalogKey,
      'itemKey': itemKey,
      'productKey': productKey,
      'platform': platform,
      'architecture': architecture,
      'version': version,
      'revision': revision,
      'update': update.toJson(),
    };
  }
}

class DownloadUpdateSettingsDocument {
  final bool enabled;
  final String provider;
  final String? feedUrl;
  final String? githubOwner;
  final String? githubRepo;
  final String channel;
  final String? channelFile;
  final List<String> allowedChannels;
  final bool allowPrerelease;
  final bool allowDowngrade;
  final String? minimumSupportedVersion;
  final int checkIntervalMinutes;
  final int rolloutPercentage;
  final String? releaseNotesUrl;

  DownloadUpdateSettingsDocument({
    required this.enabled,
    required this.provider,
    this.feedUrl,
    this.githubOwner,
    this.githubRepo,
    required this.channel,
    this.channelFile,
    required this.allowedChannels,
    required this.allowPrerelease,
    required this.allowDowngrade,
    this.minimumSupportedVersion,
    required this.checkIntervalMinutes,
    required this.rolloutPercentage,
    this.releaseNotesUrl
  });

  factory DownloadUpdateSettingsDocument.fromJson(Map<String, dynamic> json) {
    return DownloadUpdateSettingsDocument(
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('DownloadUpdateSettingsDocument.enabled is required');
        }
        return value;
      })(),
      provider: (() {
        final value = json['provider']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateSettingsDocument.provider is required');
        }
        return value;
      })(),
      feedUrl: json['feedUrl']?.toString(),
      githubOwner: json['githubOwner']?.toString(),
      githubRepo: json['githubRepo']?.toString(),
      channel: (() {
        final value = json['channel']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateSettingsDocument.channel is required');
        }
        return value;
      })(),
      channelFile: json['channelFile']?.toString(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowedChannels']);
        if (list == null) {
          throw FormatException('DownloadUpdateSettingsDocument.allowedChannels is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      allowPrerelease: (() {
        final value = json['allowPrerelease'];
        if (value is! bool) {
          throw FormatException('DownloadUpdateSettingsDocument.allowPrerelease is required');
        }
        return value;
      })(),
      allowDowngrade: (() {
        final value = json['allowDowngrade'];
        if (value is! bool) {
          throw FormatException('DownloadUpdateSettingsDocument.allowDowngrade is required');
        }
        return value;
      })(),
      minimumSupportedVersion: json['minimumSupportedVersion']?.toString(),
      checkIntervalMinutes: (() {
        final value = json['checkIntervalMinutes'];
        if (value is! int) {
          throw FormatException('DownloadUpdateSettingsDocument.checkIntervalMinutes is required');
        }
        return value;
      })(),
      rolloutPercentage: (() {
        final value = json['rolloutPercentage'];
        if (value is! int) {
          throw FormatException('DownloadUpdateSettingsDocument.rolloutPercentage is required');
        }
        return value;
      })(),
      releaseNotesUrl: json['releaseNotesUrl']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'enabled': enabled,
      'provider': provider,
      'feedUrl': feedUrl,
      'githubOwner': githubOwner,
      'githubRepo': githubRepo,
      'channel': channel,
      'channelFile': channelFile,
      'allowedChannels': allowedChannels.map((item) => item).toList(),
      'allowPrerelease': allowPrerelease,
      'allowDowngrade': allowDowngrade,
      'minimumSupportedVersion': minimumSupportedVersion,
      'checkIntervalMinutes': checkIntervalMinutes,
      'rolloutPercentage': rolloutPercentage,
      'releaseNotesUrl': releaseNotesUrl,
    };
  }
}

class DownloadPublicationRequest {
  final DownloadCatalogUpsertRequest catalog;
  final String cardKey;
  final DownloadCardUpsertRequest card;
  final List<DownloadPublicationItem> items;

  DownloadPublicationRequest({
    required this.catalog,
    required this.cardKey,
    required this.card,
    required this.items
  });

  factory DownloadPublicationRequest.fromJson(Map<String, dynamic> json) {
    return DownloadPublicationRequest(
      catalog: (() {
        final map = _sdkworkAsMap(json['catalog']);
        if (map == null) {
          throw FormatException('DownloadPublicationRequest.catalog is required');
        }
        return DownloadCatalogUpsertRequest.fromJson(map);
      })(),
      cardKey: (() {
        final value = json['cardKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadPublicationRequest.cardKey is required');
        }
        return value;
      })(),
      card: (() {
        final map = _sdkworkAsMap(json['card']);
        if (map == null) {
          throw FormatException('DownloadPublicationRequest.card is required');
        }
        return DownloadCardUpsertRequest.fromJson(map);
      })(),
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          throw FormatException('DownloadPublicationRequest.items is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : DownloadPublicationItem.fromJson(map);
      })())
            .whereType<DownloadPublicationItem>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'catalog': catalog.toJson(),
      'cardKey': cardKey,
      'card': card.toJson(),
      'items': items.map((item) => item.toJson()).toList(),
    };
  }
}

class DownloadPublicationItem {
  final String itemKey;
  final DownloadItemUpsertRequest item;
  final DownloadUpdateUpsertRequest? update;

  DownloadPublicationItem({
    required this.itemKey,
    required this.item,
    this.update
  });

  factory DownloadPublicationItem.fromJson(Map<String, dynamic> json) {
    return DownloadPublicationItem(
      itemKey: (() {
        final value = json['itemKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadPublicationItem.itemKey is required');
        }
        return value;
      })(),
      item: (() {
        final map = _sdkworkAsMap(json['item']);
        if (map == null) {
          throw FormatException('DownloadPublicationItem.item is required');
        }
        return DownloadItemUpsertRequest.fromJson(map);
      })(),
      update: (() {
        final map = _sdkworkAsMap(json['update']);
        return map == null ? null : DownloadUpdateUpsertRequest.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'itemKey': itemKey,
      'item': item.toJson(),
      'update': update?.toJson(),
    };
  }
}

class DownloadUpdateResponse {
  final bool enabled;
  final String provider;
  final String? feedUrl;
  final String? githubOwner;
  final String? githubRepo;
  final String? channelId;
  final String channelKey;
  final String? channelFile;
  final List<String> allowedChannels;
  final bool allowPrerelease;
  final bool allowDowngrade;
  final String? minimumSupportedVersion;
  final int checkIntervalMinutes;
  final int rolloutPercentage;
  final String? releaseNotesUrl;

  DownloadUpdateResponse({
    required this.enabled,
    required this.provider,
    this.feedUrl,
    this.githubOwner,
    this.githubRepo,
    this.channelId,
    required this.channelKey,
    this.channelFile,
    required this.allowedChannels,
    required this.allowPrerelease,
    required this.allowDowngrade,
    this.minimumSupportedVersion,
    required this.checkIntervalMinutes,
    required this.rolloutPercentage,
    this.releaseNotesUrl
  });

  factory DownloadUpdateResponse.fromJson(Map<String, dynamic> json) {
    return DownloadUpdateResponse(
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('DownloadUpdateResponse.enabled is required');
        }
        return value;
      })(),
      provider: (() {
        final value = json['provider']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateResponse.provider is required');
        }
        return value;
      })(),
      feedUrl: json['feedUrl']?.toString(),
      githubOwner: json['githubOwner']?.toString(),
      githubRepo: json['githubRepo']?.toString(),
      channelId: json['channelId']?.toString(),
      channelKey: (() {
        final value = json['channelKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadUpdateResponse.channelKey is required');
        }
        return value;
      })(),
      channelFile: json['channelFile']?.toString(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowedChannels']);
        if (list == null) {
          throw FormatException('DownloadUpdateResponse.allowedChannels is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      allowPrerelease: (() {
        final value = json['allowPrerelease'];
        if (value is! bool) {
          throw FormatException('DownloadUpdateResponse.allowPrerelease is required');
        }
        return value;
      })(),
      allowDowngrade: (() {
        final value = json['allowDowngrade'];
        if (value is! bool) {
          throw FormatException('DownloadUpdateResponse.allowDowngrade is required');
        }
        return value;
      })(),
      minimumSupportedVersion: json['minimumSupportedVersion']?.toString(),
      checkIntervalMinutes: (() {
        final value = json['checkIntervalMinutes'];
        if (value is! int) {
          throw FormatException('DownloadUpdateResponse.checkIntervalMinutes is required');
        }
        return value;
      })(),
      rolloutPercentage: (() {
        final value = json['rolloutPercentage'];
        if (value is! int) {
          throw FormatException('DownloadUpdateResponse.rolloutPercentage is required');
        }
        return value;
      })(),
      releaseNotesUrl: json['releaseNotesUrl']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'enabled': enabled,
      'provider': provider,
      'feedUrl': feedUrl,
      'githubOwner': githubOwner,
      'githubRepo': githubRepo,
      'channelId': channelId,
      'channelKey': channelKey,
      'channelFile': channelFile,
      'allowedChannels': allowedChannels.map((item) => item).toList(),
      'allowPrerelease': allowPrerelease,
      'allowDowngrade': allowDowngrade,
      'minimumSupportedVersion': minimumSupportedVersion,
      'checkIntervalMinutes': checkIntervalMinutes,
      'rolloutPercentage': rolloutPercentage,
      'releaseNotesUrl': releaseNotesUrl,
    };
  }
}

class DownloadUpdateUpsertRequest {
  final bool? enabled;
  final String? provider;
  final String? feedUrl;
  final String? githubOwner;
  final String? githubRepo;
  final String? channelId;
  final String? channelKey;
  final String? channelFile;
  final List<String>? allowedChannels;
  final bool? allowPrerelease;
  final bool? allowDowngrade;
  final String? minimumSupportedVersion;
  final int? checkIntervalMinutes;
  final int? rolloutPercentage;
  final String? releaseNotesUrl;

  DownloadUpdateUpsertRequest({
    this.enabled,
    this.provider,
    this.feedUrl,
    this.githubOwner,
    this.githubRepo,
    this.channelId,
    this.channelKey,
    this.channelFile,
    this.allowedChannels,
    this.allowPrerelease,
    this.allowDowngrade,
    this.minimumSupportedVersion,
    this.checkIntervalMinutes,
    this.rolloutPercentage,
    this.releaseNotesUrl
  });

  factory DownloadUpdateUpsertRequest.fromJson(Map<String, dynamic> json) {
    return DownloadUpdateUpsertRequest(
      enabled: json['enabled'] is bool ? json['enabled'] : null,
      provider: json['provider']?.toString(),
      feedUrl: json['feed_url']?.toString(),
      githubOwner: json['github_owner']?.toString(),
      githubRepo: json['github_repo']?.toString(),
      channelId: json['channel_id']?.toString(),
      channelKey: json['channel_key']?.toString(),
      channelFile: json['channel_file']?.toString(),
      allowedChannels: (() {
        final list = _sdkworkAsList(json['allowed_channels']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      allowPrerelease: json['allow_prerelease'] is bool ? json['allow_prerelease'] : null,
      allowDowngrade: json['allow_downgrade'] is bool ? json['allow_downgrade'] : null,
      minimumSupportedVersion: json['minimum_supported_version']?.toString(),
      checkIntervalMinutes: json['check_interval_minutes'] is int ? json['check_interval_minutes'] : null,
      rolloutPercentage: json['rollout_percentage'] is int ? json['rollout_percentage'] : null,
      releaseNotesUrl: json['release_notes_url']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'enabled': enabled,
      'provider': provider,
      'feed_url': feedUrl,
      'github_owner': githubOwner,
      'github_repo': githubRepo,
      'channel_id': channelId,
      'channel_key': channelKey,
      'channel_file': channelFile,
      'allowed_channels': allowedChannels?.map((item) => item).toList(),
      'allow_prerelease': allowPrerelease,
      'allow_downgrade': allowDowngrade,
      'minimum_supported_version': minimumSupportedVersion,
      'check_interval_minutes': checkIntervalMinutes,
      'rollout_percentage': rolloutPercentage,
      'release_notes_url': releaseNotesUrl,
    };
  }
}

class DownloadItemResponse {
  final String id;
  final String itemKey;
  final String platform;
  final String architecture;
  final String label;
  final String? fileName;
  final String? version;
  final String? releaseTag;
  final String? packageId;
  final String? artifactId;
  final Map<String, dynamic>? downloadSource;
  final String? sizeBytes;
  final String? checksumSha256;
  final bool primaryAction;
  final bool disabled;
  final String? unavailableLabel;
  final int sortOrder;
  final DownloadUpdateResponse? update;

  DownloadItemResponse({
    required this.id,
    required this.itemKey,
    required this.platform,
    required this.architecture,
    required this.label,
    this.fileName,
    this.version,
    this.releaseTag,
    this.packageId,
    this.artifactId,
    this.downloadSource,
    this.sizeBytes,
    this.checksumSha256,
    required this.primaryAction,
    required this.disabled,
    this.unavailableLabel,
    required this.sortOrder,
    this.update
  });

  factory DownloadItemResponse.fromJson(Map<String, dynamic> json) {
    return DownloadItemResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DownloadItemResponse.id is required');
        }
        return value;
      })(),
      itemKey: (() {
        final value = json['itemKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadItemResponse.itemKey is required');
        }
        return value;
      })(),
      platform: (() {
        final value = json['platform']?.toString();
        if (value == null) {
          throw FormatException('DownloadItemResponse.platform is required');
        }
        return value;
      })(),
      architecture: (() {
        final value = json['architecture']?.toString();
        if (value == null) {
          throw FormatException('DownloadItemResponse.architecture is required');
        }
        return value;
      })(),
      label: (() {
        final value = json['label']?.toString();
        if (value == null) {
          throw FormatException('DownloadItemResponse.label is required');
        }
        return value;
      })(),
      fileName: json['fileName']?.toString(),
      version: json['version']?.toString(),
      releaseTag: json['releaseTag']?.toString(),
      packageId: json['packageId']?.toString(),
      artifactId: json['artifactId']?.toString(),
      downloadSource: _sdkworkAsMap(json['downloadSource']),
      sizeBytes: json['sizeBytes']?.toString(),
      checksumSha256: json['checksumSha256']?.toString(),
      primaryAction: (() {
        final value = json['primaryAction'];
        if (value is! bool) {
          throw FormatException('DownloadItemResponse.primaryAction is required');
        }
        return value;
      })(),
      disabled: (() {
        final value = json['disabled'];
        if (value is! bool) {
          throw FormatException('DownloadItemResponse.disabled is required');
        }
        return value;
      })(),
      unavailableLabel: json['unavailableLabel']?.toString(),
      sortOrder: (() {
        final value = json['sortOrder'];
        if (value is! int) {
          throw FormatException('DownloadItemResponse.sortOrder is required');
        }
        return value;
      })(),
      update: (() {
        final map = _sdkworkAsMap(json['update']);
        return map == null ? null : DownloadUpdateResponse.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'itemKey': itemKey,
      'platform': platform,
      'architecture': architecture,
      'label': label,
      'fileName': fileName,
      'version': version,
      'releaseTag': releaseTag,
      'packageId': packageId,
      'artifactId': artifactId,
      'downloadSource': downloadSource,
      'sizeBytes': sizeBytes,
      'checksumSha256': checksumSha256,
      'primaryAction': primaryAction,
      'disabled': disabled,
      'unavailableLabel': unavailableLabel,
      'sortOrder': sortOrder,
      'update': update?.toJson(),
    };
  }
}

class DownloadItemUpsertRequest {
  final String? platform;
  final String? architecture;
  final String? label;
  final String? fileName;
  final String? version;
  final String? releaseTag;
  final String? packageId;
  final String? artifactId;
  final Map<String, dynamic>? downloadSource;
  final String? sizeBytes;
  final String? checksumSha256;
  final bool? primaryAction;
  final bool? disabled;
  final String? unavailableLabel;
  final int? sortOrder;

  DownloadItemUpsertRequest({
    this.platform,
    this.architecture,
    this.label,
    this.fileName,
    this.version,
    this.releaseTag,
    this.packageId,
    this.artifactId,
    this.downloadSource,
    this.sizeBytes,
    this.checksumSha256,
    this.primaryAction,
    this.disabled,
    this.unavailableLabel,
    this.sortOrder
  });

  factory DownloadItemUpsertRequest.fromJson(Map<String, dynamic> json) {
    return DownloadItemUpsertRequest(
      platform: json['platform']?.toString(),
      architecture: json['architecture']?.toString(),
      label: json['label']?.toString(),
      fileName: json['file_name']?.toString(),
      version: json['version']?.toString(),
      releaseTag: json['release_tag']?.toString(),
      packageId: json['package_id']?.toString(),
      artifactId: json['artifact_id']?.toString(),
      downloadSource: _sdkworkAsMap(json['download_source']),
      sizeBytes: json['size_bytes']?.toString(),
      checksumSha256: json['checksum_sha256']?.toString(),
      primaryAction: json['primary_action'] is bool ? json['primary_action'] : null,
      disabled: json['disabled'] is bool ? json['disabled'] : null,
      unavailableLabel: json['unavailable_label']?.toString(),
      sortOrder: json['sort_order'] is int ? json['sort_order'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'platform': platform,
      'architecture': architecture,
      'label': label,
      'file_name': fileName,
      'version': version,
      'release_tag': releaseTag,
      'package_id': packageId,
      'artifact_id': artifactId,
      'download_source': downloadSource,
      'size_bytes': sizeBytes,
      'checksum_sha256': checksumSha256,
      'primary_action': primaryAction,
      'disabled': disabled,
      'unavailable_label': unavailableLabel,
      'sort_order': sortOrder,
    };
  }
}

class DownloadCardResponse {
  final String id;
  final String cardKey;
  final String title;
  final String? description;
  final String? icon;
  final String? tone;
  final String? kind;
  final String? badge;
  final String primaryStrategy;
  final bool hidden;
  final int sortOrder;
  final List<DownloadItemResponse>? items;

  DownloadCardResponse({
    required this.id,
    required this.cardKey,
    required this.title,
    this.description,
    this.icon,
    this.tone,
    this.kind,
    this.badge,
    required this.primaryStrategy,
    required this.hidden,
    required this.sortOrder,
    this.items
  });

  factory DownloadCardResponse.fromJson(Map<String, dynamic> json) {
    return DownloadCardResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardResponse.id is required');
        }
        return value;
      })(),
      cardKey: (() {
        final value = json['cardKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardResponse.cardKey is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardResponse.title is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      icon: json['icon']?.toString(),
      tone: json['tone']?.toString(),
      kind: json['kind']?.toString(),
      badge: json['badge']?.toString(),
      primaryStrategy: (() {
        final value = json['primaryStrategy']?.toString();
        if (value == null) {
          throw FormatException('DownloadCardResponse.primaryStrategy is required');
        }
        return value;
      })(),
      hidden: (() {
        final value = json['hidden'];
        if (value is! bool) {
          throw FormatException('DownloadCardResponse.hidden is required');
        }
        return value;
      })(),
      sortOrder: (() {
        final value = json['sortOrder'];
        if (value is! int) {
          throw FormatException('DownloadCardResponse.sortOrder is required');
        }
        return value;
      })(),
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : DownloadItemResponse.fromJson(map);
      })())
            .whereType<DownloadItemResponse>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'cardKey': cardKey,
      'title': title,
      'description': description,
      'icon': icon,
      'tone': tone,
      'kind': kind,
      'badge': badge,
      'primaryStrategy': primaryStrategy,
      'hidden': hidden,
      'sortOrder': sortOrder,
      'items': items?.map((item) => item.toJson()).toList(),
    };
  }
}

class DownloadCardUpsertRequest {
  final String? title;
  final String? description;
  final String? icon;
  final String? tone;
  final String? kind;
  final String? badge;
  final String? primaryStrategy;
  final bool? hidden;
  final int? sortOrder;

  DownloadCardUpsertRequest({
    this.title,
    this.description,
    this.icon,
    this.tone,
    this.kind,
    this.badge,
    this.primaryStrategy,
    this.hidden,
    this.sortOrder
  });

  factory DownloadCardUpsertRequest.fromJson(Map<String, dynamic> json) {
    return DownloadCardUpsertRequest(
      title: json['title']?.toString(),
      description: json['description']?.toString(),
      icon: json['icon']?.toString(),
      tone: json['tone']?.toString(),
      kind: json['kind']?.toString(),
      badge: json['badge']?.toString(),
      primaryStrategy: json['primary_strategy']?.toString(),
      hidden: json['hidden'] is bool ? json['hidden'] : null,
      sortOrder: json['sort_order'] is int ? json['sort_order'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'title': title,
      'description': description,
      'icon': icon,
      'tone': tone,
      'kind': kind,
      'badge': badge,
      'primary_strategy': primaryStrategy,
      'hidden': hidden,
      'sort_order': sortOrder,
    };
  }
}

class DownloadCatalogResponse {
  final String id;
  final String? appId;
  final String catalogKey;
  final String productKey;
  final String productName;
  final String productVersion;
  final String defaultChannelKey;
  final String status;
  final String revision;
  final String? publishedAt;
  final String createdAt;
  final String updatedAt;
  final String version;
  final List<DownloadCardResponse>? cards;

  DownloadCatalogResponse({
    required this.id,
    this.appId,
    required this.catalogKey,
    required this.productKey,
    required this.productName,
    required this.productVersion,
    required this.defaultChannelKey,
    required this.status,
    required this.revision,
    this.publishedAt,
    required this.createdAt,
    required this.updatedAt,
    required this.version,
    this.cards
  });

  factory DownloadCatalogResponse.fromJson(Map<String, dynamic> json) {
    return DownloadCatalogResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.id is required');
        }
        return value;
      })(),
      appId: json['appId']?.toString(),
      catalogKey: (() {
        final value = json['catalogKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.catalogKey is required');
        }
        return value;
      })(),
      productKey: (() {
        final value = json['productKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.productKey is required');
        }
        return value;
      })(),
      productName: (() {
        final value = json['productName']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.productName is required');
        }
        return value;
      })(),
      productVersion: (() {
        final value = json['productVersion']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.productVersion is required');
        }
        return value;
      })(),
      defaultChannelKey: (() {
        final value = json['defaultChannelKey']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.defaultChannelKey is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.status is required');
        }
        return value;
      })(),
      revision: (() {
        final value = json['revision']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.revision is required');
        }
        return value;
      })(),
      publishedAt: json['publishedAt']?.toString(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.updatedAt is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogResponse.version is required');
        }
        return value;
      })(),
      cards: (() {
        final list = _sdkworkAsList(json['cards']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : DownloadCardResponse.fromJson(map);
      })())
            .whereType<DownloadCardResponse>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'catalogKey': catalogKey,
      'productKey': productKey,
      'productName': productName,
      'productVersion': productVersion,
      'defaultChannelKey': defaultChannelKey,
      'status': status,
      'revision': revision,
      'publishedAt': publishedAt,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
      'cards': cards?.map((item) => item.toJson()).toList(),
    };
  }
}

class DownloadCatalogUpsertRequest {
  final String? appId;
  final String? productKey;
  final String? productName;
  final String? productVersion;
  final String? defaultChannelKey;

  DownloadCatalogUpsertRequest({
    this.appId,
    this.productKey,
    this.productName,
    this.productVersion,
    this.defaultChannelKey
  });

  factory DownloadCatalogUpsertRequest.fromJson(Map<String, dynamic> json) {
    return DownloadCatalogUpsertRequest(
      appId: json['app_id']?.toString(),
      productKey: json['product_key']?.toString(),
      productName: json['product_name']?.toString(),
      productVersion: json['product_version']?.toString(),
      defaultChannelKey: json['default_channel_key']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'app_id': appId,
      'product_key': productKey,
      'product_name': productName,
      'product_version': productVersion,
      'default_channel_key': defaultChannelKey,
    };
  }
}

class FactoryReadinessCheck {
  final String step;
  final String status;
  final String? reason;
  final String? detail;

  FactoryReadinessCheck({
    required this.step,
    required this.status,
    this.reason,
    this.detail
  });

  factory FactoryReadinessCheck.fromJson(Map<String, dynamic> json) {
    return FactoryReadinessCheck(
      step: (() {
        final value = json['step']?.toString();
        if (value == null) {
          throw FormatException('FactoryReadinessCheck.step is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('FactoryReadinessCheck.status is required');
        }
        return value;
      })(),
      reason: json['reason']?.toString(),
      detail: json['detail']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'step': step,
      'status': status,
      'reason': reason,
      'detail': detail,
    };
  }
}

class AppFactoryReadiness {
  final String status;
  final String? blockingStep;
  final List<FactoryReadinessCheck> checks;

  AppFactoryReadiness({
    required this.status,
    this.blockingStep,
    required this.checks
  });

  factory AppFactoryReadiness.fromJson(Map<String, dynamic> json) {
    return AppFactoryReadiness(
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('AppFactoryReadiness.status is required');
        }
        return value;
      })(),
      blockingStep: json['blockingStep']?.toString(),
      checks: (() {
        final list = _sdkworkAsList(json['checks']);
        if (list == null) {
          throw FormatException('AppFactoryReadiness.checks is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : FactoryReadinessCheck.fromJson(map);
      })())
            .whereType<FactoryReadinessCheck>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'status': status,
      'blockingStep': blockingStep,
      'checks': checks.map((item) => item.toJson()).toList(),
    };
  }
}

class AppUninstallResponse {
  final String appId;
  final String uninstallStatus;
  final String appStatus;
  final bool replayed;

  AppUninstallResponse({
    required this.appId,
    required this.uninstallStatus,
    required this.appStatus,
    required this.replayed
  });

  factory AppUninstallResponse.fromJson(Map<String, dynamic> json) {
    return AppUninstallResponse(
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppUninstallResponse.appId is required');
        }
        return value;
      })(),
      uninstallStatus: (() {
        final value = json['uninstallStatus']?.toString();
        if (value == null) {
          throw FormatException('AppUninstallResponse.uninstallStatus is required');
        }
        return value;
      })(),
      appStatus: (() {
        final value = json['appStatus']?.toString();
        if (value == null) {
          throw FormatException('AppUninstallResponse.appStatus is required');
        }
        return value;
      })(),
      replayed: (() {
        final value = json['replayed'];
        if (value is! bool) {
          throw FormatException('AppUninstallResponse.replayed is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'appId': appId,
      'uninstallStatus': uninstallStatus,
      'appStatus': appStatus,
      'replayed': replayed,
    };
  }
}

class CapabilityRootTexts {
  final Map<String, String>? slogan;
  final Map<String, String>? inputPlaceholder;
  final Map<String, String>? summary;

  CapabilityRootTexts({
    this.slogan,
    this.inputPlaceholder,
    this.summary
  });

  factory CapabilityRootTexts.fromJson(Map<String, dynamic> json) {
    return CapabilityRootTexts(
      slogan: (() {
        final map = _sdkworkAsMap(json['slogan']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })(),
      inputPlaceholder: (() {
        final map = _sdkworkAsMap(json['inputPlaceholder']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })(),
      summary: (() {
        final map = _sdkworkAsMap(json['summary']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'slogan': slogan?.map((key, item) => MapEntry(key, item)),
      'inputPlaceholder': inputPlaceholder?.map((key, item) => MapEntry(key, item)),
      'summary': summary?.map((key, item) => MapEntry(key, item)),
    };
  }
}

class WorkModeTool {
  final String kind;
  final String ref;
  final Map<String, dynamic>? policy;
  final int? sortOrder;

  WorkModeTool({
    required this.kind,
    required this.ref,
    this.policy,
    this.sortOrder
  });

  factory WorkModeTool.fromJson(Map<String, dynamic> json) {
    return WorkModeTool(
      kind: (() {
        final value = json['kind']?.toString();
        if (value == null) {
          throw FormatException('WorkModeTool.kind is required');
        }
        return value;
      })(),
      ref: (() {
        final value = json['ref']?.toString();
        if (value == null) {
          throw FormatException('WorkModeTool.ref is required');
        }
        return value;
      })(),
      policy: _sdkworkAsMap(json['policy']),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'kind': kind,
      'ref': ref,
      'policy': policy,
      'sortOrder': sortOrder,
    };
  }
}

class WorkModeDefinition {
  final String key;
  final Map<String, String>? name;
  final Map<String, String>? description;
  final String systemPrompt;
  final String? iconRef;
  final int? sortOrder;
  final bool? isDefault;
  final String? status;
  final List<WorkModeTool>? tools;

  WorkModeDefinition({
    required this.key,
    this.name,
    this.description,
    required this.systemPrompt,
    this.iconRef,
    this.sortOrder,
    this.isDefault,
    this.status,
    this.tools
  });

  factory WorkModeDefinition.fromJson(Map<String, dynamic> json) {
    return WorkModeDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('WorkModeDefinition.key is required');
        }
        return value;
      })(),
      name: (() {
        final map = _sdkworkAsMap(json['name']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })(),
      description: (() {
        final map = _sdkworkAsMap(json['description']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })(),
      systemPrompt: (() {
        final value = json['systemPrompt']?.toString();
        if (value == null) {
          throw FormatException('WorkModeDefinition.systemPrompt is required');
        }
        return value;
      })(),
      iconRef: json['iconRef']?.toString(),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null,
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null,
      status: json['status']?.toString(),
      tools: (() {
        final list = _sdkworkAsList(json['tools']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : WorkModeTool.fromJson(map);
      })())
            .whereType<WorkModeTool>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'name': name?.map((key, item) => MapEntry(key, item)),
      'description': description?.map((key, item) => MapEntry(key, item)),
      'systemPrompt': systemPrompt,
      'iconRef': iconRef,
      'sortOrder': sortOrder,
      'isDefault': isDefault,
      'status': status,
      'tools': tools?.map((item) => item.toJson()).toList(),
    };
  }
}

class SceneAsset {
  final String kind;
  final String ref;
  final Map<String, dynamic>? snapshot;
  final int? sortOrder;

  SceneAsset({
    required this.kind,
    required this.ref,
    this.snapshot,
    this.sortOrder
  });

  factory SceneAsset.fromJson(Map<String, dynamic> json) {
    return SceneAsset(
      kind: (() {
        final value = json['kind']?.toString();
        if (value == null) {
          throw FormatException('SceneAsset.kind is required');
        }
        return value;
      })(),
      ref: (() {
        final value = json['ref']?.toString();
        if (value == null) {
          throw FormatException('SceneAsset.ref is required');
        }
        return value;
      })(),
      snapshot: _sdkworkAsMap(json['snapshot']),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'kind': kind,
      'ref': ref,
      'snapshot': snapshot,
      'sortOrder': sortOrder,
    };
  }
}

class SceneDefinition {
  final String key;
  final Map<String, String>? title;
  final Map<String, String>? subtitle;
  final String promptTemplate;
  final String? iconRef;
  final int? sortOrder;
  final bool? isFeatured;
  final String? status;
  final List<SceneAsset>? assets;

  SceneDefinition({
    required this.key,
    this.title,
    this.subtitle,
    required this.promptTemplate,
    this.iconRef,
    this.sortOrder,
    this.isFeatured,
    this.status,
    this.assets
  });

  factory SceneDefinition.fromJson(Map<String, dynamic> json) {
    return SceneDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('SceneDefinition.key is required');
        }
        return value;
      })(),
      title: (() {
        final map = _sdkworkAsMap(json['title']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })(),
      subtitle: (() {
        final map = _sdkworkAsMap(json['subtitle']);
        if (map == null) {
          return null;
        }
        final result = <String, String>{};
        map.forEach((key, item) {
          final deserialized = item?.toString();
          if (deserialized is String) {
            result[key] = deserialized;
          }
        });
        return result;
      })(),
      promptTemplate: (() {
        final value = json['promptTemplate']?.toString();
        if (value == null) {
          throw FormatException('SceneDefinition.promptTemplate is required');
        }
        return value;
      })(),
      iconRef: json['iconRef']?.toString(),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null,
      isFeatured: json['isFeatured'] is bool ? json['isFeatured'] : null,
      status: json['status']?.toString(),
      assets: (() {
        final list = _sdkworkAsList(json['assets']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : SceneAsset.fromJson(map);
      })())
            .whereType<SceneAsset>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'title': title?.map((key, item) => MapEntry(key, item)),
      'subtitle': subtitle?.map((key, item) => MapEntry(key, item)),
      'promptTemplate': promptTemplate,
      'iconRef': iconRef,
      'sortOrder': sortOrder,
      'isFeatured': isFeatured,
      'status': status,
      'assets': assets?.map((item) => item.toJson()).toList(),
    };
  }
}

class ModelBindingDefinition {
  final String providerCode;
  final String modelKey;
  final int? sortOrder;
  final bool? isDefault;
  final String? status;

  ModelBindingDefinition({
    required this.providerCode,
    required this.modelKey,
    this.sortOrder,
    this.isDefault,
    this.status
  });

  factory ModelBindingDefinition.fromJson(Map<String, dynamic> json) {
    return ModelBindingDefinition(
      providerCode: (() {
        final value = json['providerCode']?.toString();
        if (value == null) {
          throw FormatException('ModelBindingDefinition.providerCode is required');
        }
        return value;
      })(),
      modelKey: (() {
        final value = json['modelKey']?.toString();
        if (value == null) {
          throw FormatException('ModelBindingDefinition.modelKey is required');
        }
        return value;
      })(),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null,
      isDefault: json['isDefault'] is bool ? json['isDefault'] : null,
      status: json['status']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'providerCode': providerCode,
      'modelKey': modelKey,
      'sortOrder': sortOrder,
      'isDefault': isDefault,
      'status': status,
    };
  }
}

class MarketAssetDefinition {
  final String section;
  final String kind;
  final String ref;
  final String? categoryCode;
  final int? sortOrder;
  final bool? isFeatured;
  final String? status;
  final Map<String, dynamic>? snapshot;

  MarketAssetDefinition({
    required this.section,
    required this.kind,
    required this.ref,
    this.categoryCode,
    this.sortOrder,
    this.isFeatured,
    this.status,
    this.snapshot
  });

  factory MarketAssetDefinition.fromJson(Map<String, dynamic> json) {
    return MarketAssetDefinition(
      section: (() {
        final value = json['section']?.toString();
        if (value == null) {
          throw FormatException('MarketAssetDefinition.section is required');
        }
        return value;
      })(),
      kind: (() {
        final value = json['kind']?.toString();
        if (value == null) {
          throw FormatException('MarketAssetDefinition.kind is required');
        }
        return value;
      })(),
      ref: (() {
        final value = json['ref']?.toString();
        if (value == null) {
          throw FormatException('MarketAssetDefinition.ref is required');
        }
        return value;
      })(),
      categoryCode: json['categoryCode']?.toString(),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null,
      isFeatured: json['isFeatured'] is bool ? json['isFeatured'] : null,
      status: json['status']?.toString(),
      snapshot: _sdkworkAsMap(json['snapshot'])
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'section': section,
      'kind': kind,
      'ref': ref,
      'categoryCode': categoryCode,
      'sortOrder': sortOrder,
      'isFeatured': isFeatured,
      'status': status,
      'snapshot': snapshot,
    };
  }
}

class EmbedDefinition {
  final String key;
  final String kind;
  final String? serverRef;
  final String? endpointUrl;
  final String? transport;
  final String? authMode;
  final List<String>? scopes;
  final int? sortOrder;
  final String? status;

  EmbedDefinition({
    required this.key,
    required this.kind,
    this.serverRef,
    this.endpointUrl,
    this.transport,
    this.authMode,
    this.scopes,
    this.sortOrder,
    this.status
  });

  factory EmbedDefinition.fromJson(Map<String, dynamic> json) {
    return EmbedDefinition(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('EmbedDefinition.key is required');
        }
        return value;
      })(),
      kind: (() {
        final value = json['kind']?.toString();
        if (value == null) {
          throw FormatException('EmbedDefinition.kind is required');
        }
        return value;
      })(),
      serverRef: json['serverRef']?.toString(),
      endpointUrl: json['endpointUrl']?.toString(),
      transport: json['transport']?.toString(),
      authMode: json['authMode']?.toString(),
      scopes: (() {
        final list = _sdkworkAsList(json['scopes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      sortOrder: json['sortOrder'] is int ? json['sortOrder'] : null,
      status: json['status']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'kind': kind,
      'serverRef': serverRef,
      'endpointUrl': endpointUrl,
      'transport': transport,
      'authMode': authMode,
      'scopes': scopes?.map((item) => item).toList(),
      'sortOrder': sortOrder,
      'status': status,
    };
  }
}

class AppCapabilityResponse {
  final String appId;
  final String status;
  final String distributionScope;
  final String? avatarUrl;
  final String? oauthClientId;
  final String? defaultWorkModeKey;
  final int configSchemaVersion;
  final String? currentRevisionId;
  final String? publishedRevisionId;
  final String? publishedAt;
  final CapabilityRootTexts? texts;
  final List<WorkModeDefinition>? workModes;
  final List<SceneDefinition>? scenes;
  final List<ModelBindingDefinition>? models;
  final List<MarketAssetDefinition>? market;
  final List<EmbedDefinition>? embeds;
  final String? createdAt;
  final String? updatedAt;
  final String version;

  AppCapabilityResponse({
    required this.appId,
    required this.status,
    required this.distributionScope,
    this.avatarUrl,
    this.oauthClientId,
    this.defaultWorkModeKey,
    required this.configSchemaVersion,
    this.currentRevisionId,
    this.publishedRevisionId,
    this.publishedAt,
    this.texts,
    this.workModes,
    this.scenes,
    this.models,
    this.market,
    this.embeds,
    this.createdAt,
    this.updatedAt,
    required this.version
  });

  factory AppCapabilityResponse.fromJson(Map<String, dynamic> json) {
    return AppCapabilityResponse(
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('AppCapabilityResponse.appId is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('AppCapabilityResponse.status is required');
        }
        return value;
      })(),
      distributionScope: (() {
        final value = json['distributionScope']?.toString();
        if (value == null) {
          throw FormatException('AppCapabilityResponse.distributionScope is required');
        }
        return value;
      })(),
      avatarUrl: json['avatarUrl']?.toString(),
      oauthClientId: json['oauthClientId']?.toString(),
      defaultWorkModeKey: json['defaultWorkModeKey']?.toString(),
      configSchemaVersion: (() {
        final value = json['configSchemaVersion'];
        if (value is! int) {
          throw FormatException('AppCapabilityResponse.configSchemaVersion is required');
        }
        return value;
      })(),
      currentRevisionId: json['currentRevisionId']?.toString(),
      publishedRevisionId: json['publishedRevisionId']?.toString(),
      publishedAt: json['publishedAt']?.toString(),
      texts: (() {
        final map = _sdkworkAsMap(json['texts']);
        return map == null ? null : CapabilityRootTexts.fromJson(map);
      })(),
      workModes: (() {
        final list = _sdkworkAsList(json['workModes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : WorkModeDefinition.fromJson(map);
      })())
            .whereType<WorkModeDefinition>()
            .toList();
      })(),
      scenes: (() {
        final list = _sdkworkAsList(json['scenes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : SceneDefinition.fromJson(map);
      })())
            .whereType<SceneDefinition>()
            .toList();
      })(),
      models: (() {
        final list = _sdkworkAsList(json['models']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : ModelBindingDefinition.fromJson(map);
      })())
            .whereType<ModelBindingDefinition>()
            .toList();
      })(),
      market: (() {
        final list = _sdkworkAsList(json['market']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : MarketAssetDefinition.fromJson(map);
      })())
            .whereType<MarketAssetDefinition>()
            .toList();
      })(),
      embeds: (() {
        final list = _sdkworkAsList(json['embeds']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : EmbedDefinition.fromJson(map);
      })())
            .whereType<EmbedDefinition>()
            .toList();
      })(),
      createdAt: json['createdAt']?.toString(),
      updatedAt: json['updatedAt']?.toString(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('AppCapabilityResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'appId': appId,
      'status': status,
      'distributionScope': distributionScope,
      'avatarUrl': avatarUrl,
      'oauthClientId': oauthClientId,
      'defaultWorkModeKey': defaultWorkModeKey,
      'configSchemaVersion': configSchemaVersion,
      'currentRevisionId': currentRevisionId,
      'publishedRevisionId': publishedRevisionId,
      'publishedAt': publishedAt,
      'texts': texts?.toJson(),
      'workModes': workModes?.map((item) => item.toJson()).toList(),
      'scenes': scenes?.map((item) => item.toJson()).toList(),
      'models': models?.map((item) => item.toJson()).toList(),
      'market': market?.map((item) => item.toJson()).toList(),
      'embeds': embeds?.map((item) => item.toJson()).toList(),
      'createdAt': createdAt,
      'updatedAt': updatedAt,
      'version': version,
    };
  }
}

class ReplaceAppCapabilityRequest {
  final String? distributionScope;
  final String? avatarUrl;
  final String? oauthClientId;
  final String? defaultWorkModeKey;
  final CapabilityRootTexts? texts;
  final List<WorkModeDefinition>? workModes;
  final List<SceneDefinition>? scenes;
  final List<ModelBindingDefinition>? models;
  final List<MarketAssetDefinition>? market;
  final List<EmbedDefinition>? embeds;
  final String? expectedVersion;
  final bool? submitForReview;

  ReplaceAppCapabilityRequest({
    this.distributionScope,
    this.avatarUrl,
    this.oauthClientId,
    this.defaultWorkModeKey,
    this.texts,
    this.workModes,
    this.scenes,
    this.models,
    this.market,
    this.embeds,
    this.expectedVersion,
    this.submitForReview
  });

  factory ReplaceAppCapabilityRequest.fromJson(Map<String, dynamic> json) {
    return ReplaceAppCapabilityRequest(
      distributionScope: json['distributionScope']?.toString(),
      avatarUrl: json['avatarUrl']?.toString(),
      oauthClientId: json['oauthClientId']?.toString(),
      defaultWorkModeKey: json['defaultWorkModeKey']?.toString(),
      texts: (() {
        final map = _sdkworkAsMap(json['texts']);
        return map == null ? null : CapabilityRootTexts.fromJson(map);
      })(),
      workModes: (() {
        final list = _sdkworkAsList(json['workModes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : WorkModeDefinition.fromJson(map);
      })())
            .whereType<WorkModeDefinition>()
            .toList();
      })(),
      scenes: (() {
        final list = _sdkworkAsList(json['scenes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : SceneDefinition.fromJson(map);
      })())
            .whereType<SceneDefinition>()
            .toList();
      })(),
      models: (() {
        final list = _sdkworkAsList(json['models']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : ModelBindingDefinition.fromJson(map);
      })())
            .whereType<ModelBindingDefinition>()
            .toList();
      })(),
      market: (() {
        final list = _sdkworkAsList(json['market']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : MarketAssetDefinition.fromJson(map);
      })())
            .whereType<MarketAssetDefinition>()
            .toList();
      })(),
      embeds: (() {
        final list = _sdkworkAsList(json['embeds']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : EmbedDefinition.fromJson(map);
      })())
            .whereType<EmbedDefinition>()
            .toList();
      })(),
      expectedVersion: json['expectedVersion']?.toString(),
      submitForReview: json['submitForReview'] is bool ? json['submitForReview'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'distributionScope': distributionScope,
      'avatarUrl': avatarUrl,
      'oauthClientId': oauthClientId,
      'defaultWorkModeKey': defaultWorkModeKey,
      'texts': texts?.toJson(),
      'workModes': workModes?.map((item) => item.toJson()).toList(),
      'scenes': scenes?.map((item) => item.toJson()).toList(),
      'models': models?.map((item) => item.toJson()).toList(),
      'market': market?.map((item) => item.toJson()).toList(),
      'embeds': embeds?.map((item) => item.toJson()).toList(),
      'expectedVersion': expectedVersion,
      'submitForReview': submitForReview,
    };
  }
}

class SubmitCapabilityReviewRequest {
  final String? note;

  SubmitCapabilityReviewRequest({
    this.note
  });

  factory SubmitCapabilityReviewRequest.fromJson(Map<String, dynamic> json) {
    return SubmitCapabilityReviewRequest(
      note: json['note']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'note': note,
    };
  }
}

class DecideCapabilityReviewRequest {
  final String decision;
  final String? decisionCode;
  final String? decisionNote;

  DecideCapabilityReviewRequest({
    required this.decision,
    this.decisionCode,
    this.decisionNote
  });

  factory DecideCapabilityReviewRequest.fromJson(Map<String, dynamic> json) {
    return DecideCapabilityReviewRequest(
      decision: (() {
        final value = json['decision']?.toString();
        if (value == null) {
          throw FormatException('DecideCapabilityReviewRequest.decision is required');
        }
        return value;
      })(),
      decisionCode: json['decisionCode']?.toString(),
      decisionNote: json['decisionNote']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'decision': decision,
      'decisionCode': decisionCode,
      'decisionNote': decisionNote,
    };
  }
}

class CapabilityReviewResponse {
  final String id;
  final String appId;
  final String revisionId;
  final int attemptNo;
  final String status;
  final String submittedBy;
  final String submittedAt;
  final String? reviewerId;
  final String? decidedAt;
  final String? decisionCode;
  final String? decisionNote;
  final String? note;
  final String version;

  CapabilityReviewResponse({
    required this.id,
    required this.appId,
    required this.revisionId,
    required this.attemptNo,
    required this.status,
    required this.submittedBy,
    required this.submittedAt,
    this.reviewerId,
    this.decidedAt,
    this.decisionCode,
    this.decisionNote,
    this.note,
    required this.version
  });

  factory CapabilityReviewResponse.fromJson(Map<String, dynamic> json) {
    return CapabilityReviewResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('CapabilityReviewResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('CapabilityReviewResponse.appId is required');
        }
        return value;
      })(),
      revisionId: (() {
        final value = json['revisionId']?.toString();
        if (value == null) {
          throw FormatException('CapabilityReviewResponse.revisionId is required');
        }
        return value;
      })(),
      attemptNo: (() {
        final value = json['attemptNo'];
        if (value is! int) {
          throw FormatException('CapabilityReviewResponse.attemptNo is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('CapabilityReviewResponse.status is required');
        }
        return value;
      })(),
      submittedBy: (() {
        final value = json['submittedBy']?.toString();
        if (value == null) {
          throw FormatException('CapabilityReviewResponse.submittedBy is required');
        }
        return value;
      })(),
      submittedAt: (() {
        final value = json['submittedAt']?.toString();
        if (value == null) {
          throw FormatException('CapabilityReviewResponse.submittedAt is required');
        }
        return value;
      })(),
      reviewerId: json['reviewerId']?.toString(),
      decidedAt: json['decidedAt']?.toString(),
      decisionCode: json['decisionCode']?.toString(),
      decisionNote: json['decisionNote']?.toString(),
      note: json['note']?.toString(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('CapabilityReviewResponse.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'revisionId': revisionId,
      'attemptNo': attemptNo,
      'status': status,
      'submittedBy': submittedBy,
      'submittedAt': submittedAt,
      'reviewerId': reviewerId,
      'decidedAt': decidedAt,
      'decisionCode': decisionCode,
      'decisionNote': decisionNote,
      'note': note,
      'version': version,
    };
  }
}

class CapabilityRevisionResponse {
  final String id;
  final String appId;
  final int revisionNo;
  final String source;
  final String sha256;
  final int schemaVersion;
  final String createdAt;
  final String? createdBy;
  final Map<String, dynamic>? snapshot;

  CapabilityRevisionResponse({
    required this.id,
    required this.appId,
    required this.revisionNo,
    required this.source,
    required this.sha256,
    required this.schemaVersion,
    required this.createdAt,
    this.createdBy,
    this.snapshot
  });

  factory CapabilityRevisionResponse.fromJson(Map<String, dynamic> json) {
    return CapabilityRevisionResponse(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('CapabilityRevisionResponse.id is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('CapabilityRevisionResponse.appId is required');
        }
        return value;
      })(),
      revisionNo: (() {
        final value = json['revisionNo'];
        if (value is! int) {
          throw FormatException('CapabilityRevisionResponse.revisionNo is required');
        }
        return value;
      })(),
      source: (() {
        final value = json['source']?.toString();
        if (value == null) {
          throw FormatException('CapabilityRevisionResponse.source is required');
        }
        return value;
      })(),
      sha256: (() {
        final value = json['sha256']?.toString();
        if (value == null) {
          throw FormatException('CapabilityRevisionResponse.sha256 is required');
        }
        return value;
      })(),
      schemaVersion: (() {
        final value = json['schemaVersion'];
        if (value is! int) {
          throw FormatException('CapabilityRevisionResponse.schemaVersion is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('CapabilityRevisionResponse.createdAt is required');
        }
        return value;
      })(),
      createdBy: json['createdBy']?.toString(),
      snapshot: _sdkworkAsMap(json['snapshot'])
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'appId': appId,
      'revisionNo': revisionNo,
      'source': source,
      'sha256': sha256,
      'schemaVersion': schemaVersion,
      'createdAt': createdAt,
      'createdBy': createdBy,
      'snapshot': snapshot,
    };
  }
}

class DomainZonesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesListResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DomainZonesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesUpdateResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesVerificationFilesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesVerificationFilesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesVerificationFilesListResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesVerificationFilesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesVerificationFilesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesVerificationFilesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesVerificationFilesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesVerificationFilesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesVerificationFilesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesVerificationFilesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DomainZonesVerificationFilesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesVerificationFilesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesVerificationFilesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesVerificationFilesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesVerificationFilesCheckResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesVerificationFilesCheckResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesVerificationFilesCheckResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesVerificationFilesCheckResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesVerificationFilesCheckResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesVerificationFilesCheckResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesVerificationFilesCheckResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesHostnamesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesHostnamesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesHostnamesListResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesHostnamesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesHostnamesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesHostnamesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesHostnamesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesHostnamesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesHostnamesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesHostnamesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DomainZonesHostnamesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesHostnamesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesHostnamesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesHostnamesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesHostnamesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesHostnamesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesHostnamesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesHostnamesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesHostnamesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesHostnamesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesHostnamesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesHostnamesUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesHostnamesUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesHostnamesUpdateResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesHostnamesUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesHostnamesUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesHostnamesUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesHostnamesUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesHostnamesVerifyResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesHostnamesVerifyResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesHostnamesVerifyResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesHostnamesVerifyResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesHostnamesVerifyResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesHostnamesVerifyResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesHostnamesVerifyResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesHostnameClaimsEnsureResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesHostnameClaimsEnsureResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesHostnameClaimsEnsureResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesHostnameClaimsEnsureResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesHostnameClaimsEnsureResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesHostnameClaimsEnsureResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesHostnameClaimsEnsureResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesDnsRecordsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesDnsRecordsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesDnsRecordsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DomainZonesDnsRecordsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesDnsRecordsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesDnsRecordsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesDnsRecordsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesDnsRecordsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesDnsRecordsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesDnsRecordsListResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesDnsRecordsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesDnsRecordsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesDnsRecordsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesDnsRecordsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesDnsRecordsSyncResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesDnsRecordsSyncResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesDnsRecordsSyncResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesDnsRecordsSyncResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesDnsRecordsSyncResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesDnsRecordsSyncResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesDnsRecordsSyncResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesDnsRecordsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesDnsRecordsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesDnsRecordsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesDnsRecordsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesDnsRecordsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesDnsRecordsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesDnsRecordsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesDnsRecordsStatusUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesDnsRecordsStatusUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesDnsRecordsStatusUpdateResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesDnsRecordsStatusUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesDnsRecordsStatusUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesDnsRecordsStatusUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesDnsRecordsStatusUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DomainZonesDnsRecordsVerifyResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DomainZonesDnsRecordsVerifyResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DomainZonesDnsRecordsVerifyResponse.fromJson(Map<String, dynamic> json) {
    return DomainZonesDnsRecordsVerifyResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DomainZonesDnsRecordsVerifyResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DomainZonesDnsRecordsVerifyResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DomainZonesDnsRecordsVerifyResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CloudAccountsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CloudAccountsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CloudAccountsListResponse.fromJson(Map<String, dynamic> json) {
    return CloudAccountsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CloudAccountsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CloudAccountsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CloudAccountsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  CloudAccountsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CloudAccountsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return CloudAccountsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CloudAccountsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CloudAccountsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CloudAccountsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesListResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return CertificatesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesUpdateResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesArtifactsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesArtifactsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesArtifactsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesArtifactsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesArtifactsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesArtifactsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesArtifactsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesRenewResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesRenewResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesRenewResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesRenewResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesRenewResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesRenewResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesRenewResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesRenewalsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesRenewalsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesRenewalsListResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesRenewalsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesRenewalsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesRenewalsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesRenewalsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesRefreshResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesRefreshResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesRefreshResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesRefreshResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesRefreshResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesRefreshResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesRefreshResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AcmeAccountsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AcmeAccountsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AcmeAccountsListResponse.fromJson(Map<String, dynamic> json) {
    return AcmeAccountsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AcmeAccountsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AcmeAccountsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AcmeAccountsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AcmeAccountsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AcmeAccountsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AcmeAccountsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AcmeAccountsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AcmeAccountsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesRevokedListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesRevokedListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesRevokedListResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesRevokedListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesRevokedListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesRevokedListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesRevokedListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesRevokeResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesRevokeResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesRevokeResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesRevokeResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesRevokeResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesRevokeResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesRevokeResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AcmeAccountEnvironmentRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AcmeAccountEnvironmentRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AcmeAccountEnvironmentRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AcmeAccountEnvironmentRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AcmeAccountEnvironmentRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AcmeAccountEnvironmentRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountEnvironmentRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesAccountUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesAccountUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesAccountUpdateResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesAccountUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesAccountUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesAccountUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesAccountUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AcmeAccountsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AcmeAccountsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AcmeAccountsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AcmeAccountsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AcmeAccountsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AcmeAccountsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AcmeAccountsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesActivationUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesActivationUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesActivationUpdateResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesActivationUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesActivationUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesActivationUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesActivationUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesChallengesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesChallengesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesChallengesListResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesChallengesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesChallengesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesChallengesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesChallengesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesChallengeVerifyResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesChallengeVerifyResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesChallengeVerifyResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesChallengeVerifyResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesChallengeVerifyResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesChallengeVerifyResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesChallengeVerifyResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesChallengeCheckResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesChallengeCheckResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesChallengeCheckResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesChallengeCheckResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesChallengeCheckResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesChallengeCheckResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesChallengeCheckResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CertificatesArchiveRetryResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CertificatesArchiveRetryResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CertificatesArchiveRetryResponse.fromJson(Map<String, dynamic> json) {
    return CertificatesArchiveRetryResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CertificatesArchiveRetryResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CertificatesArchiveRetryResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CertificatesArchiveRetryResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UploadSessionsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  UploadSessionsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UploadSessionsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return UploadSessionsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UploadSessionsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('UploadSessionsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UploadSessionsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UploadSessionsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UploadSessionsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UploadSessionsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return UploadSessionsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UploadSessionsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('UploadSessionsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UploadSessionsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UploadSessionsCompleteResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UploadSessionsCompleteResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UploadSessionsCompleteResponse.fromJson(Map<String, dynamic> json) {
    return UploadSessionsCompleteResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UploadSessionsCompleteResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('UploadSessionsCompleteResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UploadSessionsCompleteResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UploadSessionsCancelResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UploadSessionsCancelResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UploadSessionsCancelResponse.fromJson(Map<String, dynamic> json) {
    return UploadSessionsCancelResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UploadSessionsCancelResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('UploadSessionsCancelResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UploadSessionsCancelResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ArtifactsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ArtifactsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ArtifactsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ArtifactsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ArtifactsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ArtifactsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ArtifactsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ArtifactsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ArtifactsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ArtifactsListResponse.fromJson(Map<String, dynamic> json) {
    return ArtifactsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ArtifactsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ArtifactsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ArtifactsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ArtifactsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ArtifactsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ArtifactsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return ArtifactsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ArtifactsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ArtifactsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ArtifactsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsListResponse.fromJson(Map<String, dynamic> json) {
    return AppsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsReadinessRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsReadinessRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsReadinessRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppsReadinessRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsReadinessRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsReadinessRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsReadinessRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsUninstallResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsUninstallResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsUninstallResponse.fromJson(Map<String, dynamic> json) {
    return AppsUninstallResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsUninstallResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsUninstallResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsUninstallResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsActivateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsActivateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsActivateResponse.fromJson(Map<String, dynamic> json) {
    return AppsActivateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsActivateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsActivateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsActivateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsDomainsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsDomainsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsDomainsListResponse.fromJson(Map<String, dynamic> json) {
    return AppsDomainsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsDomainsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsDomainsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsDomainsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCompositionUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCompositionUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCompositionUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsCompositionUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCompositionUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCompositionUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCompositionUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsPauseResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsPauseResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsPauseResponse.fromJson(Map<String, dynamic> json) {
    return AppsPauseResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsPauseResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsPauseResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsPauseResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsEnvVariablesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsEnvVariablesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsEnvVariablesListResponse.fromJson(Map<String, dynamic> json) {
    return AppsEnvVariablesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsEnvVariablesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsEnvVariablesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsEnvVariablesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsEnvVariablesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppsEnvVariablesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsEnvVariablesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppsEnvVariablesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsEnvVariablesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsEnvVariablesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsEnvVariablesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsHealthChecksListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsHealthChecksListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsHealthChecksListResponse.fromJson(Map<String, dynamic> json) {
    return AppsHealthChecksListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsHealthChecksListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsHealthChecksListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsHealthChecksListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsHealthChecksCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppsHealthChecksCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsHealthChecksCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppsHealthChecksCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsHealthChecksCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsHealthChecksCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsHealthChecksCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceSpecsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceSpecsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceSpecsListResponse.fromJson(Map<String, dynamic> json) {
    return AppsSourceSpecsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceSpecsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceSpecsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceSpecsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceSpecsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceSpecsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceSpecsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppsSourceSpecsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceSpecsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceSpecsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceSpecsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceSpecsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceSpecsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceSpecsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppsSourceSpecsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceSpecsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceSpecsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceSpecsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceSpecsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceSpecsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceSpecsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsSourceSpecsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceSpecsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceSpecsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceSpecsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceSpecsUpdatePutResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceSpecsUpdatePutResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceSpecsUpdatePutResponse.fromJson(Map<String, dynamic> json) {
    return AppsSourceSpecsUpdatePutResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceSpecsUpdatePutResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceSpecsUpdatePutResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceSpecsUpdatePutResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppsSourceRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsSourceUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsSourceValidateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsSourceValidateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsSourceValidateResponse.fromJson(Map<String, dynamic> json) {
    return AppsSourceValidateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsSourceValidateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsSourceValidateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsSourceValidateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsRemixRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsRemixRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsRemixRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppsRemixRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsRemixRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsRemixRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsRemixRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsRemixUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsRemixUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsRemixUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsRemixUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsRemixUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsRemixUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsRemixUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsResourceLinksListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsResourceLinksListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsResourceLinksListResponse.fromJson(Map<String, dynamic> json) {
    return AppsResourceLinksListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsResourceLinksListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsResourceLinksListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsResourceLinksListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsResourceLinksUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsResourceLinksUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsResourceLinksUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsResourceLinksUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsResourceLinksUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsResourceLinksUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsResourceLinksUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class PlatformTargetsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  PlatformTargetsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory PlatformTargetsListResponse.fromJson(Map<String, dynamic> json) {
    return PlatformTargetsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('PlatformTargetsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('PlatformTargetsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class PlatformTargetsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  PlatformTargetsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory PlatformTargetsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return PlatformTargetsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('PlatformTargetsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('PlatformTargetsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class PlatformTargetsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  PlatformTargetsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory PlatformTargetsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return PlatformTargetsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('PlatformTargetsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('PlatformTargetsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('PlatformTargetsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SourceRepositoriesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SourceRepositoriesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SourceRepositoriesListResponse.fromJson(Map<String, dynamic> json) {
    return SourceRepositoriesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SourceRepositoriesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SourceRepositoriesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoriesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SourceRepositoriesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  SourceRepositoriesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SourceRepositoriesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return SourceRepositoriesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SourceRepositoriesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SourceRepositoriesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoriesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SourceRepositoriesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SourceRepositoriesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SourceRepositoriesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return SourceRepositoriesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SourceRepositoriesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SourceRepositoriesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SourceRepositoriesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class BuildTemplatesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  BuildTemplatesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory BuildTemplatesListResponse.fromJson(Map<String, dynamic> json) {
    return BuildTemplatesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('BuildTemplatesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('BuildTemplatesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplatesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class BuildTemplatesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  BuildTemplatesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory BuildTemplatesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return BuildTemplatesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('BuildTemplatesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('BuildTemplatesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplatesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class BuildTemplatesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  BuildTemplatesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory BuildTemplatesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return BuildTemplatesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('BuildTemplatesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('BuildTemplatesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('BuildTemplatesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class BuildsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  BuildsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory BuildsListResponse.fromJson(Map<String, dynamic> json) {
    return BuildsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('BuildsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('BuildsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('BuildsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class BuildsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  BuildsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory BuildsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return BuildsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('BuildsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('BuildsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('BuildsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class BuildsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  BuildsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory BuildsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return BuildsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('BuildsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('BuildsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('BuildsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class BuildsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  BuildsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory BuildsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return BuildsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('BuildsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('BuildsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('BuildsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class PackagesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  PackagesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory PackagesListResponse.fromJson(Map<String, dynamic> json) {
    return PackagesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('PackagesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('PackagesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('PackagesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class PackagesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  PackagesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory PackagesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return PackagesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('PackagesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('PackagesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('PackagesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class PackagesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  PackagesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory PackagesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return PackagesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('PackagesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('PackagesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('PackagesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ReleasesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ReleasesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ReleasesListResponse.fromJson(Map<String, dynamic> json) {
    return ReleasesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ReleasesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ReleasesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ReleasesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ReleasesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ReleasesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ReleasesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ReleasesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ReleasesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ReleasesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ReleasesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ReleasesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ReleasesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ReleasesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return ReleasesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ReleasesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ReleasesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ReleasesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelReleasesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelReleasesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelReleasesListResponse.fromJson(Map<String, dynamic> json) {
    return ChannelReleasesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelReleasesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelReleasesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleasesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelReleasesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelReleasesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelReleasesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ChannelReleasesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelReleasesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelReleasesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleasesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelReleasesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelReleasesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelReleasesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return ChannelReleasesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelReleasesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelReleasesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleasesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelReleasesUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelReleasesUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelReleasesUpdateResponse.fromJson(Map<String, dynamic> json) {
    return ChannelReleasesUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelReleasesUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelReleasesUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleasesUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelReleasesPublishCommandsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelReleasesPublishCommandsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelReleasesPublishCommandsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ChannelReleasesPublishCommandsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelReleasesPublishCommandsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelReleasesPublishCommandsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelReleasesPublishCommandsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelDirectUploadPlansCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelDirectUploadPlansCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelDirectUploadPlansCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ChannelDirectUploadPlansCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelDirectUploadPlansCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelDirectUploadPlansCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelDirectUploadPlansCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelsListResponse.fromJson(Map<String, dynamic> json) {
    return ChannelsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return ChannelsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ChannelsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ChannelsRolloutsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ChannelsRolloutsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ChannelsRolloutsListResponse.fromJson(Map<String, dynamic> json) {
    return ChannelsRolloutsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ChannelsRolloutsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ChannelsRolloutsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ChannelsRolloutsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DeploymentsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DeploymentsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DeploymentsListResponse.fromJson(Map<String, dynamic> json) {
    return DeploymentsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DeploymentsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DeploymentsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DeploymentsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DeploymentsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DeploymentsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DeploymentsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DeploymentsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DeploymentsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DeploymentsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DeploymentsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DeploymentsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DeploymentsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DeploymentsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return DeploymentsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DeploymentsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DeploymentsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DeploymentsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DeploymentsVmDispatchCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DeploymentsVmDispatchCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DeploymentsVmDispatchCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DeploymentsVmDispatchCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DeploymentsVmDispatchCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DeploymentsVmDispatchCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DeploymentsVmDispatchCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DeploymentsVmObservationsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DeploymentsVmObservationsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DeploymentsVmObservationsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DeploymentsVmObservationsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DeploymentsVmObservationsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DeploymentsVmObservationsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DeploymentsVmObservationsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SigningIdentitiesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SigningIdentitiesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SigningIdentitiesListResponse.fromJson(Map<String, dynamic> json) {
    return SigningIdentitiesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SigningIdentitiesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SigningIdentitiesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentitiesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SigningIdentitiesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  SigningIdentitiesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SigningIdentitiesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return SigningIdentitiesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SigningIdentitiesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SigningIdentitiesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentitiesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SigningIdentitiesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SigningIdentitiesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SigningIdentitiesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return SigningIdentitiesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SigningIdentitiesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SigningIdentitiesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SigningIdentitiesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UsageEventsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UsageEventsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UsageEventsListResponse.fromJson(Map<String, dynamic> json) {
    return UsageEventsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UsageEventsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('UsageEventsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UsageEventsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CdnDomainsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CdnDomainsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CdnDomainsListResponse.fromJson(Map<String, dynamic> json) {
    return CdnDomainsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CdnDomainsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CdnDomainsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CdnDomainsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  CdnDomainsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CdnDomainsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return CdnDomainsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CdnDomainsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CdnDomainsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class CdnDomainsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  CdnDomainsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory CdnDomainsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return CdnDomainsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('CdnDomainsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('CdnDomainsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('CdnDomainsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class StorageSnapshotsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  StorageSnapshotsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory StorageSnapshotsListResponse.fromJson(Map<String, dynamic> json) {
    return StorageSnapshotsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('StorageSnapshotsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('StorageSnapshotsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('StorageSnapshotsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppDatabaseProfilesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppDatabaseProfilesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppDatabaseProfilesListResponse.fromJson(Map<String, dynamic> json) {
    return AppDatabaseProfilesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppDatabaseProfilesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppDatabaseProfilesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfilesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppDatabaseProfilesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppDatabaseProfilesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppDatabaseProfilesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppDatabaseProfilesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppDatabaseProfilesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppDatabaseProfilesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfilesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppDatabaseProfilesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppDatabaseProfilesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppDatabaseProfilesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppDatabaseProfilesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppDatabaseProfilesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppDatabaseProfilesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfilesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppDatabaseProfilesUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppDatabaseProfilesUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppDatabaseProfilesUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppDatabaseProfilesUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppDatabaseProfilesUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppDatabaseProfilesUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseProfilesUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppDatabaseMigrationsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppDatabaseMigrationsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppDatabaseMigrationsListResponse.fromJson(Map<String, dynamic> json) {
    return AppDatabaseMigrationsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppDatabaseMigrationsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppDatabaseMigrationsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppDatabaseMigrationsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppDatabaseMigrationsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppDatabaseMigrationsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppDatabaseMigrationsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppDatabaseMigrationsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppDatabaseMigrationsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppDatabaseMigrationsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppDatabaseMigrationsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppDatabaseMigrationsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppDatabaseMigrationsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppDatabaseMigrationsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppDatabaseMigrationsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppDatabaseMigrationsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppEnvironmentsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppEnvironmentsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppEnvironmentsListResponse.fromJson(Map<String, dynamic> json) {
    return AppEnvironmentsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppEnvironmentsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppEnvironmentsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppEnvironmentsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppEnvironmentsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppEnvironmentsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppEnvironmentsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppEnvironmentsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppEnvironmentsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppEnvironmentsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppEnvironmentsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppEnvironmentsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppEnvironmentsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppEnvironmentsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppEnvironmentsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppEnvironmentsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppEnvironmentsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppEnvironmentsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppEnvironmentsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppEnvironmentsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppEnvironmentsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppEnvironmentPromotionsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppEnvironmentPromotionsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppEnvironmentPromotionsListResponse.fromJson(Map<String, dynamic> json) {
    return AppEnvironmentPromotionsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppEnvironmentPromotionsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppEnvironmentPromotionsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentPromotionsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppEnvironmentPromotionsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AppEnvironmentPromotionsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppEnvironmentPromotionsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AppEnvironmentPromotionsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppEnvironmentPromotionsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppEnvironmentPromotionsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppEnvironmentPromotionsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsCategoriesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsCategoriesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsCategoriesListResponse.fromJson(Map<String, dynamic> json) {
    return ScaffoldsCategoriesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsCategoriesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsCategoriesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsCategoriesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class MarketplaceScaffoldsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  MarketplaceScaffoldsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory MarketplaceScaffoldsListResponse.fromJson(Map<String, dynamic> json) {
    return MarketplaceScaffoldsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('MarketplaceScaffoldsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('MarketplaceScaffoldsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('MarketplaceScaffoldsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class MarketplaceScaffoldsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  MarketplaceScaffoldsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory MarketplaceScaffoldsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return MarketplaceScaffoldsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('MarketplaceScaffoldsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('MarketplaceScaffoldsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('MarketplaceScaffoldsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class MarketplaceScaffoldsInstallResponse {
  final int code;
  final dynamic data;
  final String traceId;

  MarketplaceScaffoldsInstallResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory MarketplaceScaffoldsInstallResponse.fromJson(Map<String, dynamic> json) {
    return MarketplaceScaffoldsInstallResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('MarketplaceScaffoldsInstallResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('MarketplaceScaffoldsInstallResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('MarketplaceScaffoldsInstallResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsListResponse.fromJson(Map<String, dynamic> json) {
    return ScaffoldsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ScaffoldsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return ScaffoldsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return ScaffoldsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsSubmitResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsSubmitResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsSubmitResponse.fromJson(Map<String, dynamic> json) {
    return ScaffoldsSubmitResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsSubmitResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsSubmitResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsSubmitResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsVersionsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsVersionsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsVersionsListResponse.fromJson(Map<String, dynamic> json) {
    return ScaffoldsVersionsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsVersionsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsVersionsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsVersionsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ScaffoldsVersionsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ScaffoldsVersionsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ScaffoldsVersionsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ScaffoldsVersionsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ScaffoldsVersionsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ScaffoldsVersionsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ScaffoldsVersionsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DownloadCatalogPublicRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DownloadCatalogPublicRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DownloadCatalogPublicRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return DownloadCatalogPublicRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DownloadCatalogPublicRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DownloadCatalogPublicRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DownloadConfigPublicRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DownloadConfigPublicRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DownloadConfigPublicRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return DownloadConfigPublicRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DownloadConfigPublicRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DownloadConfigPublicRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigPublicRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DownloadConfigRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DownloadConfigRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DownloadConfigRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return DownloadConfigRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DownloadConfigRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DownloadConfigRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DownloadPublicationsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DownloadPublicationsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DownloadPublicationsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DownloadPublicationsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DownloadPublicationsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DownloadPublicationsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DownloadPublicationsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCapabilityRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCapabilityRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCapabilityRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppsCapabilityRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCapabilityRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCapabilityRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCapabilityRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCapabilityUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCapabilityUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCapabilityUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsCapabilityUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCapabilityUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCapabilityUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCapabilityUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCapabilityReviewsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCapabilityReviewsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCapabilityReviewsListResponse.fromJson(Map<String, dynamic> json) {
    return AppsCapabilityReviewsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCapabilityReviewsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCapabilityReviewsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCapabilityReviewsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCapabilitySubmitResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCapabilitySubmitResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCapabilitySubmitResponse.fromJson(Map<String, dynamic> json) {
    return AppsCapabilitySubmitResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCapabilitySubmitResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCapabilitySubmitResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCapabilitySubmitResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCapabilityReviewsDecisionUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCapabilityReviewsDecisionUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCapabilityReviewsDecisionUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AppsCapabilityReviewsDecisionUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCapabilityReviewsDecisionUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCapabilityReviewsDecisionUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCapabilityReviewsDecisionUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCapabilityRevisionsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCapabilityRevisionsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCapabilityRevisionsListResponse.fromJson(Map<String, dynamic> json) {
    return AppsCapabilityRevisionsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCapabilityRevisionsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCapabilityRevisionsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCapabilityRevisionsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AppsCapabilityRevisionsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AppsCapabilityRevisionsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AppsCapabilityRevisionsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AppsCapabilityRevisionsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AppsCapabilityRevisionsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AppsCapabilityRevisionsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AppsCapabilityRevisionsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateConfigRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateConfigRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateConfigRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return UpdateConfigRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateConfigRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateConfigRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsListResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('UpdateTargetsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsSummaryRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsSummaryRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsSummaryRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsSummaryRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsSummaryRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsSummaryRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsReleasesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsReleasesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsReleasesListResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsReleasesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsReleasesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('UpdateTargetsReleasesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsReleasesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsReleasePublishResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsReleasePublishResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsReleasePublishResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsReleasePublishResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsReleasePublishResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsReleasePublishResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsReleasesRollbackResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsReleasesRollbackResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsReleasesRollbackResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsReleasesRollbackResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsReleasesRollbackResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsReleasesRollbackResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class UpdateTargetsRolloutPublishResponse {
  final int code;
  final dynamic data;
  final String traceId;

  UpdateTargetsRolloutPublishResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory UpdateTargetsRolloutPublishResponse.fromJson(Map<String, dynamic> json) {
    return UpdateTargetsRolloutPublishResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('UpdateTargetsRolloutPublishResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('UpdateTargetsRolloutPublishResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}
