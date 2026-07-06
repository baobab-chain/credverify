import { Injectable } from '@nestjs/common';
import { nativeToScVal } from '@stellar/stellar-sdk';
import { SorobanClientService } from '../common/soroban-client.service';

@Injectable()
export class CredentialsService {
  constructor(private readonly soroban: SorobanClientService) {}

  async issueCredential(
    issuerAddress: string,
    holderAddress: string,
    credentialType: string,
    title: string,
    institution: string,
  ) {
    return this.soroban.invoke('issue_credential', [
      nativeToScVal(issuerAddress, { type: 'address' }),
      nativeToScVal(holderAddress, { type: 'address' }),
      nativeToScVal(credentialType, { type: 'symbol' }),
      nativeToScVal(title, { type: 'symbol' }),
      nativeToScVal(institution, { type: 'symbol' }),
    ]);
  }

  async revokeCredential(credentialId: number, issuerAddress: string) {
    return this.soroban.invoke('revoke_credential', [
      nativeToScVal(issuerAddress, { type: 'address' }),
      nativeToScVal(credentialId, { type: 'u32' }),
    ]);
  }

  async verifyCredential(credentialId: number) {
    return this.soroban.invoke('verify_credential', [
      nativeToScVal(credentialId, { type: 'u32' }),
    ]);
  }
}
