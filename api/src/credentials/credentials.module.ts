import { Module } from '@nestjs/common';
import { CredentialsController } from './credentials.controller';
import { CredentialsService } from './credentials.service';
import { SorobanClientService } from '../common/soroban-client.service';

@Module({
  controllers: [CredentialsController],
  providers: [CredentialsService, SorobanClientService],
})
export class CredentialsModule {}
