import { Injectable } from '@nestjs/common';
import { nativeToScVal } from '@stellar/stellar-sdk';
import { SorobanClientService } from '../common/soroban-client.service';

@Injectable()
export class IssuersService {
  constructor(private readonly soroban: SorobanClientService) {}

  async registerIssuer(issuerAddress: string, name: string) {
    return this.soroban.invoke('register_issuer', [
      nativeToScVal(issuerAddress, { type: 'address' }),
      nativeToScVal(name, { type: 'symbol' }),
    ]);
  }

  async isRegistered(issuerAddress: string) {
    return this.soroban.invoke('is_issuer_registered', [
      nativeToScVal(issuerAddress, { type: 'address' }),
    ]);
  }
}
