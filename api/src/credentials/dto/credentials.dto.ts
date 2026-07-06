import { IsString } from 'class-validator';

export class IssueCredentialDto {
  @IsString()
  issuerAddress: string;

  @IsString()
  holderAddress: string;

  @IsString()
  credentialType: string;

  @IsString()
  title: string;

  @IsString()
  institution: string;
}

export class RevokeCredentialDto {
  @IsString()
  issuerAddress: string;
}
