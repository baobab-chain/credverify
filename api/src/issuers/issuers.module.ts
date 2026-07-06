import { Module } from '@nestjs/common';
import { IssuersController } from './issuers.controller';
import { IssuersService } from './issuers.service';
import { SorobanClientService } from '../common/soroban-client.service';

@Module({
  controllers: [IssuersController],
  providers: [IssuersService, SorobanClientService],
})
export class IssuersModule {}
